//! The container's tree, watched: a scope on the proxy, relayed.

use std::sync::Arc;

use futures_util::StreamExt as _;

use super::super::family::Family;
use super::super::render;
use super::super::run::Run;
use diverge_sdk::container_proxy::outside::endpoints::filesystem::tree::client::execute as tree;
use diverge_sdk::shared::error::Error;

/// Open a `filesystem::tree` scope on the proxy and put every frame of
/// it on the caller's channel, the snapshot first and then every change
/// as it comes; an error last, then the finish. The proxy's finish ends
/// the channel without one; a caller that reads no more of the channel
/// ends it too, with the finish. The proxy scope is registered with the
/// run, which stops it when the run shuts down, and is stopped here when
/// the channel ends first.
pub(crate) async fn filetree<F: Family>(run: Arc<Run>, channel: u32) {
    let (mut frames, handle) = match tree::execute(&run.proxy).await {
        Ok(opened) => opened,
        Err(error) => {
            run.respond(channel, F::filetree_error(&render::proxy(error))).await;
            run.finish(channel).await;
            return;
        }
    };
    run.trees.lock().await.insert(handle.scope(), handle.clone());
    loop {
        let frame = tokio::select! {
            frame = frames.next() => frame,
            () = run.scope.cancelled(channel) => break,
        };
        match frame {
            Some(Ok(frame)) => run.respond(channel, F::filetree(frame)).await,
            // The proxy's connection ending is the container stopped: the
            // run over, and the tree's end, not its failure.
            Some(Err(tree::ExecuteStreamError::Closed)) | None => break,
            Some(Err(tree::ExecuteStreamError::TooLarge)) => {
                run.respond(channel, F::filetree_too_large()).await;
                break;
            }
            Some(Err(error)) => {
                run.respond(channel, F::filetree_error(&proxy_error(error))).await;
                break;
            }
        }
    }
    run.finish(channel).await;
    // Taken out before it is stopped, so the run's shutdown and this
    // never both stop it; a scope the proxy already ended takes the
    // stop as nothing.
    if run.trees.lock().await.remove(&handle.scope()).is_some() {
        let _ = handle.cancel().await;
    }
}

/// The proxy's stream failing, in the wire's one error shape: its
/// own words where it refused, this end's rendering otherwise.
fn proxy_error(error: tree::ExecuteStreamError) -> Error {
    match error {
        tree::ExecuteStreamError::Refused(error) => error,
        error => render::proxy(error),
    }
}
