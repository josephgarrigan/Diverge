//! The container's tool calls outward: the served tools, merged.

use std::sync::Arc;

use diverge_sdk::provider::client::McpServer;
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ErrorData, ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResult,
};

use super::Answerer;
use crate::containers::mcp::{self, Context, Notifications};

impl Answerer {
    /// The merge's context for this run — for an agent, what
    /// [`AgentRun::context`](crate::containers::AgentRun::context)
    /// makes.
    fn context(&self) -> Context {
        Context {
            civilization: Arc::clone(&self.civilization),
            user: self.key,
            stamp: self.stamp.clone(),
            served: Arc::clone(&self.served),
            cause: diverge_sdk::civilization::lifecycle::Cause::AgentActive,
        }
    }
}

/// The five exchanges over the run's served tools, each a use of the
/// container and, for the four that are answered, in flight for the
/// agent from the ask to the answer — however the answer comes,
/// since the guard counts out when the future ends. An exchange asked
/// before the run's registration is answered waits for it first, so
/// that it is answered over the tools the program declared and not
/// over none: see [`Answerer::settled`]. Where the registration was
/// refused it is answered over what is served, which is nothing.
impl McpServer for Answerer {
    type Notifications = Notifications;

    async fn list_tools(&self, params: Option<PaginatedRequestParams>) -> Result<ListToolsResult, ErrorData> {
        self.settled().await;
        let _flying = self.inflight.enter();
        self.touch();
        mcp::list_tools(&self.context(), params).await
    }

    async fn list_resources(&self, params: Option<PaginatedRequestParams>) -> Result<ListResourcesResult, ErrorData> {
        self.settled().await;
        let _flying = self.inflight.enter();
        self.touch();
        mcp::list_resources(&self.context(), params).await
    }

    async fn call_tool(&self, params: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
        self.settled().await;
        let _flying = self.inflight.enter();
        self.touch();
        mcp::call_tool(&self.context(), params).await
    }

    async fn read_resource(&self, params: ReadResourceRequestParams) -> Result<ReadResourceResult, ErrorData> {
        self.settled().await;
        let _flying = self.inflight.enter();
        self.touch();
        mcp::read_resource(&self.context(), params).await
    }

    async fn notifications(&self) -> Self::Notifications {
        mcp::notifications(&self.context()).await
    }
}
