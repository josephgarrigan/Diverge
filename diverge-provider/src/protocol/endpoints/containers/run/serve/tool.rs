//! The tools family's own exchanges: the five MCP exchanges, the close
//! of a caller's MCP session, and the question an authorizer is asked, channels on the begin scope, each
//! passed on to the proxy as it came, the session it names with it.

use std::sync::Arc;

use futures_util::StreamExt as _;

use super::super::encoded::encoded;
use super::super::render;
use super::super::run::Run;
use diverge_sdk::provider::endpoints::containers::client::{ChannelStreamError, UnaryError};
use diverge_sdk::shared::containers::authorizer;
use diverge_sdk::shared::mcp;
use diverge_sdk::shared::mcp::session::Sessioned;

/// What a tool container's caller opens, past the shared six.
#[derive(Debug)]
pub(crate) enum Exchange {
    /// What tools the server has.
    ListTools(Sessioned<mcp::list_tools::request::Request>),
    /// What resources it has.
    ListResources(Sessioned<mcp::list_resources::request::Request>),
    /// Run one tool.
    CallTool(Sessioned<mcp::call_tool::request::Request>),
    /// Read one resource.
    ReadResource(Sessioned<mcp::read_resource::request::Request>),
    /// Everything it says on its own account, on one caller's session.
    Notifications(Sessioned<mcp::notifications::request::Request>),
    /// One caller's session, closed.
    CloseSession(Sessioned<mcp::close_session::request::Request>),
    /// Whether a request is authorized.
    Authorizer(authorizer::request::Request),
}

/// Serve one, to the end: the proxy's answer on the caller's channel
/// — the result, or the MCP error, as the container's server gave it
/// — then the finish; or the finish alone where the proxy could not
/// serve it; an answer over the limit, as the proxy says it is.
/// Notifications are relayed until the proxy ends them or
/// the caller cancels the channel, or its scope is over, which lets the
/// proxy's stream go — sending the proxy that stream's cancel — and
/// finishes the channel. A close is relayed as the
/// four unary exchanges are: the proxy's `Closed` or its error, then
/// the finish. So is an authorizer's question, but that one the proxy
/// could not serve is answered with an error that says so, since its
/// caller has a request waiting on it.
pub(crate) async fn serve(run: Arc<Run>, channel: u32, exchange: Exchange) {
    let Some(begin) = run.begin.tools() else {
        // An agent container has no MCP server of its own; nothing
        // classifies into this on one.
        run.finish(channel).await;
        return;
    };
    match exchange {
        Exchange::ListTools(request) => {
            let answer = match begin.list_tools(request).await {
                Ok(result) => encoded(&mcp::list_tools::response::Frame::Result(result)),
                Err(UnaryError::Refused(error)) => encoded(&mcp::list_tools::response::Frame::Error(error)),
                Err(UnaryError::TooLarge) => encoded(&mcp::list_tools::response::Frame::TooLarge),
                Err(_) => None,
            };
            run.respond(channel, answer).await;
        }
        Exchange::ListResources(request) => {
            let answer = match begin.list_resources(request).await {
                Ok(result) => encoded(&mcp::list_resources::response::Frame::Result(result)),
                Err(UnaryError::Refused(error)) => encoded(&mcp::list_resources::response::Frame::Error(error)),
                Err(UnaryError::TooLarge) => encoded(&mcp::list_resources::response::Frame::TooLarge),
                Err(_) => None,
            };
            run.respond(channel, answer).await;
        }
        Exchange::CallTool(request) => {
            let answer = match begin.call_tool(request).await {
                Ok(result) => encoded(&mcp::call_tool::response::Frame::Result(result)),
                Err(UnaryError::Refused(error)) => encoded(&mcp::call_tool::response::Frame::Error(error)),
                Err(UnaryError::TooLarge) => encoded(&mcp::call_tool::response::Frame::TooLarge),
                Err(_) => None,
            };
            run.respond(channel, answer).await;
        }
        Exchange::ReadResource(request) => {
            let answer = match begin.read_resource(request).await {
                Ok(result) => encoded(&mcp::read_resource::response::Frame::Result(result)),
                Err(UnaryError::Refused(error)) => encoded(&mcp::read_resource::response::Frame::Error(error)),
                Err(UnaryError::TooLarge) => encoded(&mcp::read_resource::response::Frame::TooLarge),
                Err(_) => None,
            };
            run.respond(channel, answer).await;
        }
        Exchange::CloseSession(request) => {
            let answer = match begin.close_session(&request.session).await {
                Ok(()) => encoded(&mcp::close_session::response::Frame::Closed),
                Err(UnaryError::Refused(error)) => encoded(&mcp::close_session::response::Frame::Error(error)),
                Err(UnaryError::TooLarge) => encoded(&mcp::close_session::response::Frame::TooLarge),
                Err(_) => None,
            };
            run.respond(channel, answer).await;
        }
        Exchange::Authorizer(request) => {
            let answer = match begin.authorize(request).await {
                Ok(answer) => authorizer::response::Frame::Answer(answer),
                Err(UnaryError::Refused(error)) => authorizer::response::Frame::Error(error),
                Err(UnaryError::TooLarge) => authorizer::response::Frame::TooLarge,
                Err(error) => authorizer::response::Frame::Error(render::proxy(error)),
            };
            run.respond(channel, encoded(&answer)).await;
        }
        Exchange::Notifications(request) => {
            if let Ok(mut notifications) = begin.notifications(request.session).await {
                loop {
                    let item = tokio::select! {
                        item = notifications.next() => item,
                        () = run.scope.cancelled(channel) => break,
                    };
                    match item {
                        Some(Ok(notification)) => {
                            let frame = match notification {
                                Some(notification) => mcp::notifications::response::Frame::Notification(notification),
                                None => mcp::notifications::response::Frame::TooLarge,
                            };
                            run.respond(channel, encoded(&frame)).await;
                        }
                        Some(Err(ChannelStreamError::Refused(error))) => {
                            run.respond(channel, encoded(&mcp::notifications::response::Frame::Error(error)))
                                .await;
                            break;
                        }
                        Some(Err(_)) | None => break,
                    }
                }
            }
        }
    }
    run.finish(channel).await;
}
