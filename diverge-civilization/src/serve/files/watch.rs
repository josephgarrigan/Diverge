//! A watch of a container's tree, whole.

use std::future::Future;
use std::pin::Pin;

use diverge_sdk::shared::filetree::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::StreamExt as _;

use super::cancelled;
use crate::containers::Opened;

/// How a family sends one frame of the tree.
pub type SendFrame<'a> = &'a (dyn for<'b> Fn(&'b ScopeHandle, Frame) -> Pin<Box<dyn Future<Output = ()> + Send + 'b>> + Sync);

/// Send a snapshot of the container's whole tree, then every change
/// as it comes, until the
/// client cancels, the provider's stream ends — the run over — or it
/// fails, which is the error after what was sent. A snapshot the
/// provider sends again is sent whole.
pub async fn watch(scope: &ScopeHandle, opened: &Opened, send: SendFrame<'_>) -> Result<(), String> {
    let mut provider = opened.filetree().await?;
    loop {
        tokio::select! {
            frame = provider.next() => match frame {
                Some(Ok(frame)) => send(scope, frame).await,
                Some(Err(error)) => return Err(error),
                None => return Ok(()),
            },
            () = cancelled(scope) => return Ok(()),
        }
    }
}
