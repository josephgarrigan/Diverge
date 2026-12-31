//! Whether a request is authorized, asked of the program.

use diverge_sdk::shared::containers::authorizer::{request, response};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::encode::fitting;
use crate::program::{self, Failed};
use crate::proxy::Proxy;
use crate::reply::reply;

/// The question put to the program, and its answer or why it gave none,
/// then the finish. It is not the container's activity: it moves the
/// container neither active nor inactive.
pub async fn authorizer(proxy: &Proxy, scope: &ScopeHandle, channel: u32, request: request::Request) {
    let frame = match program::authorize(&proxy.upstream, &request).await {
        Ok(answer) => response::Frame::Answer(answer),
        Err(Failed::Error(error)) => response::Frame::Error(error),
        Err(Failed::TooLarge) => response::Frame::TooLarge,
    };
    reply(scope, channel, fitting(&frame, &response::Frame::TooLarge)).await;
}
