//! Watching a tool's container tree.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::filetree::client::request;
use diverge_sdk::civilization::endpoints::tools::filetree::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{resolve};
use crate::containers::StartError;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store;

/// Send the tree and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `NotFound` for a template that is none, an owner it has no tool under,
/// or a tool gone since; else the tool's container deployed if it was
/// down (see [`files::open_tool`]), which failing is the `Error`, and a
/// snapshot of the whole tree, then every change until the client
/// cancels, the run ends, or the stream fails. The watch holds the tool's
/// run up for its whole length, so the tool's idle clock counts from its
/// end.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    drop(conn);
    let opened = match files::open_tool(civilization, tool.id, diverge_sdk::civilization::lifecycle::Cause::Filetree).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => {
            reply::reply(scope, &Frame::NotFound).await;
            return Ok(());
        }
        Err(error) => {
            reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    let outcome = files::watch(scope, &opened, &|scope, frame| {
        Box::pin(async move {
            reply::reply(scope, &Frame::Filetree(frame)).await;
        })
    })
    .await;
    if let Err(error) = outcome {
        reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
    }
    Ok(())
}
