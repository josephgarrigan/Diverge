//! A tool container's begin: the arguments registered, and the
//! exchanges with the tool's own MCP server served.

use std::sync::Arc;

use diverge_sdk::container_proxy::outside::endpoints::tools::begin::client::{channel_request, request};
use diverge_sdk::container_proxy::outside::endpoints::tools::begin::server::response;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::encode::json_fits;
use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::civilization::endpoints::postgres::compartments::Kind;
use tokio::task::JoinSet;

use super::Family;
use crate::encode::{encoded, fitting};
use crate::program::Failed;
use crate::proxy::{Begun, Proxy};
use crate::{inside, program, tool};

/// Serve the begin for the connection's life.
///
/// A second begin on the connection is `Error`, then the finish, and
/// the first goes on. Otherwise the arguments, the template and the
/// image are registered with the program's server — its refusal is the `Error`,
/// in its own words, and the connection has not begun — the server is
/// asked its name, once — see [`tool::name`], whose refusal is the
/// `Error` likewise — and then
/// `Begun` goes out carrying that name.
/// The scope is published to every surface inside the container, and
/// every channel the server opens on the scope is served on a task
/// of its own: one exchange with the tool's
/// server each — its answer as the tool's server gave it, the exchange
/// entered and left as the container's activity — the notifications
/// for as long as the channel lives, a session's close answered once
/// the session is removed, the server's half of a
/// database connection until the driver hangs up. A channel this end
/// cannot read is finished with nothing. The
/// scope is the connection's life.
///
/// Every task it starts is its own — the channels', and for an agent
/// the resident notifications ask — held in one set: those that ended
/// are reaped before the next channel is taken, so the set holds what
/// is in flight and no more; the finish is followed by the rest,
/// awaited, each ending with its channel; and the connection ending,
/// which aborts this task, aborts every one of them with it.
pub async fn tools(proxy: Arc<Proxy>, scope: ScopeHandle, frame: request::Frame) {
    if !proxy.claim_begin().await {
        refuse(&scope, Failed::Error(super::agents::begun())).await;
        return;
    }
    if let Err(error) = program::register(&proxy.upstream, frame.arguments, frame.template, frame.which, frame.image, Kind::Tool).await {
        proxy.release_begin().await;
        refuse(&scope, error).await;
        return;
    }
    let name = match tool::name().await {
        Ok(name) => name,
        Err(error) => {
            proxy.release_begin().await;
            refuse(&scope, error).await;
            return;
        }
    };
    if !json_fits(&name) {
        proxy.release_begin().await;
        refuse(&scope, Failed::TooLarge).await;
        return;
    }
    let scope = Arc::new(scope);
    let begun = response::Registered {
        name,
    };
    if let Some(payload) = encoded(&response::Frame::Begun(begun)) {
        scope.send_response(&payload).await;
    }
    proxy.publish(Begun {
        scope: Arc::clone(&scope),
        family: Family::Tools,
    });

    let mut tasks = JoinSet::new();
    loop {
        // Finished ones, so the set does not grow for the life of the
        // connection.
        while tasks.try_join_next().is_some() {}
        let Some(bytes) = scope.recv_channel_request().await else {
            break;
        };
        let Ok(ClientFrame::ChannelRequest { channel, payload, .. }) = ClientFrame::decode(&bytes) else {
            continue;
        };
        let proxy = Arc::clone(&proxy);
        let scope = Arc::clone(&scope);
        match channel_request::Frame::decode(payload) {
            Ok(channel_request::Frame::Civilization(request)) => {
                tasks.spawn(inside::civilization::attach(proxy, scope, channel, request.connection_id));
            }
            Ok(channel_request::Frame::Postgres(request)) => {
                tasks.spawn(inside::postgres::attach(proxy, scope, channel, request.connection_id));
            }
            Ok(channel_request::Frame::McpListTools(request)) => {
                tasks.spawn(async move { tool::list_tools(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::McpListResources(request)) => {
                tasks.spawn(async move { tool::list_resources(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::McpCallTool(request)) => {
                tasks.spawn(async move { tool::call_tool(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::McpReadResource(request)) => {
                tasks.spawn(async move { tool::read_resource(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::McpNotifications(request)) => {
                tasks.spawn(async move { tool::notifications(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::McpCloseSession(request)) => {
                tasks.spawn(async move { tool::close_session(&proxy, &scope, channel, request).await });
            }
            Ok(channel_request::Frame::Authorizer(request)) => {
                tasks.spawn(async move { tool::authorizer(&proxy, &scope, channel, request).await });
            }
            // A notification stream's cancel is acted on where it
            // arrives, and none is filed here: one that is named
            // nothing open, as a request that will not decode is.
            Ok(channel_request::Frame::McpNotificationsCancel(_)) | Err(_) => {
                tasks.spawn(async move { scope.send_channel_response_finish(channel).await });
            }
        }
    }
    scope.send_response_finish().await;
    while tasks.join_next().await.is_some() {}
}

/// The `Error`, or `TooLarge` for one over the limit, then the finish:
/// the connection has not begun.
async fn refuse(scope: &ScopeHandle, failed: Failed) {
    let frame = match failed {
        Failed::Error(error) => response::Frame::Error(error),
        Failed::TooLarge => response::Frame::TooLarge,
    };
    if let Some(payload) = fitting(&frame, &response::Frame::TooLarge) {
        scope.send_response(&payload).await;
    }
    scope.send_response_finish().await;
}
