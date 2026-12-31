//! One of the container's server's resources, read.

use diverge_sdk::shared::mcp::session::Sessioned;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::mcp::read_resource::{request, response};

use super::{keep_progress, outcome};
use crate::encode::fitting;
use crate::proxy::Proxy;
use crate::reply::reply;

/// One exchange, entered and left as the container's activity: the
/// result, the container's image under `_meta`, or the error, then
/// the finish.
pub async fn read_resource(proxy: &Proxy, scope: &ScopeHandle, channel: u32, mut request: Sessioned<request::Request>) {
    keep_progress(&mut request.request.0);
    proxy.activity.enter(scope).await;
    let frame = match proxy.sessions.get(&request.session).await.client().await {
        Err(error) => response::Frame::Error(error),
        Ok(client) => match outcome(client.read_resource(request.request.0).await) {
            Ok(result) => response::Frame::Result(result),
            Err(error) => response::Frame::Error(error),
        },
    };
    reply(scope, channel, fitting(&frame, &response::Frame::TooLarge)).await;
    proxy.activity.leave(scope).await;
}
