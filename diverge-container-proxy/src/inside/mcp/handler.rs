//! The MCP server the agent talks to — every method a relay; a tool
//! container's program is answered that it has no such server.

use std::sync::Arc;

use diverge_sdk::wire::decode::Decode;
use diverge_sdk::shared::mcp;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, Implementation,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResponse, RequestParamsMeta, ServerCapabilities,
    ServerConfig, SubscriptionFilter,
};
use rmcp::service::{NotificationContext, RequestContext, SubscriptionContext};
use rmcp::{ErrorData, RoleServer, ServerHandler};

use crate::ask::{self, Asked};
use super::carry;
use crate::begin::Family;
use crate::own::Own;
use crate::proxy::{Begun, Proxy};

/// A compliant MCP server whose answers all live somewhere else.
///
/// Each method puts the program's own `_meta`, which rmcp took off
/// the wire into the context, back into the params, a `progressToken`
/// there replaced as rule 6 of [`Peers`](super::peers::Peers) says and
/// nothing else set, sends its exchange as one of the proxy's own asks on
/// the begin scope, and decodes the one frame that answers it. The
/// errors an MCP server on the far side sent travel through as
/// themselves — their JSON-RPC codes are content — and the failures
/// of the relay itself arrive as internal errors in the same
/// vocabulary.
#[derive(Clone)]
pub struct Handler {
    proxy: Arc<Proxy>,
}

impl Handler {
    pub fn new(proxy: Arc<Proxy>) -> Self {
        Handler { proxy }
    }

    /// One ask, one answer.
    ///
    /// An ask is answered when one frame arrived AND its channel
    /// finished. The failures are the ones no retry could cure, and
    /// there is no connection to retry on: the far side's deliberate
    /// empty finish, an answer this crate could not read, an ask that
    /// would not encode, and the connection gone. One over the limit is
    /// not asked at all.
    async fn exchange<F>(&self, own: Own) -> Result<F, ErrorData>
    where
        F: for<'a> Decode<'a>,
    {
        self.proxy.gate.open();
        let bytes = ask::own(&self.proxy, own).await.map_err(|asked| match asked {
            Asked::Encode => ErrorData::internal_error("the exchange did not encode", None),
            Asked::TooLarge => mcp::too_large("the request"),
            Asked::Empty => unserved(),
            Asked::Died => gone(),
        })?;
        F::decode(&bytes).map_err(|_| unreadable())
    }

    /// The begin, waited for as every ask waits for it: a proxy
    /// without one is a proxy whose connection is gone. A tool
    /// container's begin is no begin for this server: a tool
    /// container makes no tool call outward, and every method answers
    /// its program so.
    async fn begun(&self) -> Result<Begun, ErrorData> {
        let begun = self.proxy.begun().await.ok_or_else(gone)?;
        match begun.family {
            Family::Agents => Ok(begun),
            Family::Tools => Err(outward()),
        }
    }
}

impl ServerHandler for Handler {
    /// Tools, resources, and the list-changed notifications the
    /// resident stream broadcasts — advertised, because a client that
    /// was not promised a notification is entitled to ignore it.
    /// `resources.subscribe` is deliberately absent: `resources/
    /// subscribe` is not one of the wire's exchanges, so it is a
    /// promise this server could not keep.
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::default();
        info.capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_tool_list_changed()
            .enable_resources()
            .enable_resources_list_changed()
            .build();
        // Expanded HERE, not in rmcp: `env!` reads the crate being
        // compiled, so the default introduces every server as "rmcp".
        info.server_info =
            Implementation::new("diverge", env!("CARGO_PKG_VERSION"));
        info
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let mut request = request.unwrap_or_default();
        self.begun().await?;
        carry(&mut request, &context.meta);
        match self
            .exchange(Own::McpListTools(
                mcp::list_tools::request::Request(Some(request)),
            ))
            .await?
        {
            mcp::list_tools::response::Frame::Result(result) => Ok(result),
            mcp::list_tools::response::Frame::Error(error) => Err(error),
            mcp::list_tools::response::Frame::TooLarge => Err(mcp::too_large("the answer")),
        }
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let mut request = request.unwrap_or_default();
        self.begun().await?;
        carry(&mut request, &context.meta);
        match self
            .exchange(Own::McpListResources(
                mcp::list_resources::request::Request(Some(request)),
            ))
            .await?
        {
            mcp::list_resources::response::Frame::Result(result) => Ok(result),
            mcp::list_resources::response::Frame::Error(error) => Err(error),
            mcp::list_resources::response::Frame::TooLarge => Err(mcp::too_large("the answer")),
        }
    }

    /// The one method that never returns `Err(ErrorData)`: every
    /// `ErrorData` — the far side's refusal and the relay's own
    /// unanswered/unreadable — becomes a tool-level error result the
    /// agent can read and react to. An `Err` out of `call_tool` is
    /// thereby reserved for the MCP link itself failing, which is a
    /// distinction the loop on the other side depends on.
    async fn call_tool(
        &self,
        mut request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if let Err(error) = self.begun().await {
            return Ok(failed(error).into());
        }
        carry(&mut request, &context.meta);
        let token = self.proxy.peers.call(context.meta.get_progress_token(), context.peer.clone()).await;
        if let Some(token) = &token {
            request.set_progress_token(token.clone());
        }
        let result = match self
            .exchange(Own::McpCallTool(
                mcp::call_tool::request::Request(request),
            ))
            .await
        {
            Ok(mcp::call_tool::response::Frame::Result(result)) => result,
            Ok(mcp::call_tool::response::Frame::Error(error)) => failed(error),
            Ok(mcp::call_tool::response::Frame::TooLarge) => failed(mcp::too_large("the answer")),
            Err(error) => failed(error),
        };
        self.proxy.peers.called(token).await;
        Ok(result.into())
    }

    async fn read_resource(
        &self,
        mut request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        self.begun().await?;
        carry(&mut request, &context.meta);
        let token = self.proxy.peers.call(context.meta.get_progress_token(), context.peer.clone()).await;
        if let Some(token) = &token {
            request.set_progress_token(token.clone());
        }
        let read = self
            .exchange(Own::McpReadResource(
                mcp::read_resource::request::Request(request),
            ))
            .await;
        self.proxy.peers.called(token).await;
        match read? {
            mcp::read_resource::response::Frame::Result(result) => {
                Ok(result.into())
            }
            mcp::read_resource::response::Frame::Error(error) => Err(error),
            mcp::read_resource::response::Frame::TooLarge => Err(mcp::too_large("the answer")),
        }
    }

    /// A session that initialized is a session the resident
    /// notifications stream addresses from now on — registration is
    /// the whole of what happens here. The stream itself is one per
    /// PROXY, not per session: see [`notifications`](fn@super::notifications).
    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        self.proxy.peers.insert(context.peer.clone()).await;
    }

    /// A client of 2026-07-28 has no session to be addressed by: it
    /// hears the resident stream through a `subscriptions/listen` stream
    /// instead. Whatever it asks for is accepted, and rmcp trims it to
    /// what [`get_info`](Self::get_info) advertises: the tool-list and
    /// resource-list changes, the same notifications a session hears.
    fn accepted_subscription_filter(&self, requested: &SubscriptionFilter) -> Option<SubscriptionFilter> {
        Some(requested.clone())
    }

    /// One listen stream, for as long as it is open: its sink is
    /// registered beside the sessions' peers, and let go when the client
    /// ends it. It opens the gate, as any exchange does, so the resident
    /// stream is there to hear even before the client's first call.
    async fn listen(&self, context: SubscriptionContext) -> Result<(), ErrorData> {
        self.proxy.gate.open();
        let id = self.proxy.peers.listen(context.sink().clone()).await;
        context.cancelled().await;
        self.proxy.peers.unlisten(id).await;
        Ok(())
    }
}

/// An `ErrorData`, as the tool-level error result it becomes: the
/// whole error as JSON text, `is_error` set, so nothing the far side
/// said is lost on the way to the agent.
fn failed(error: ErrorData) -> rmcp::model::CallToolResult {
    let text = serde_json::to_string(&error)
        .unwrap_or_else(|_| error.to_string());
    rmcp::model::CallToolResult::error(vec![
        rmcp::model::ContentBlock::text(text),
    ])
}

/// A tool container's program calling: a tool container makes no
/// tool call outward, and the wire has no channel for one.
fn outward() -> ErrorData {
    ErrorData::invalid_request("a tool container makes no tool call outward", None)
}

/// The far side's deliberate empty finish: the exchange could not be
/// served.
fn unserved() -> ErrorData {
    ErrorData::internal_error("the caller could not serve the exchange", None)
}

/// Something answered and this crate could not read it.
fn unreadable() -> ErrorData {
    ErrorData::internal_error("the caller's answer could not be read", None)
}

/// The connection ended with the exchange open: the caller is gone,
/// and so is the container, shortly.
fn gone() -> ErrorData {
    ErrorData::internal_error("the caller went away", None)
}
