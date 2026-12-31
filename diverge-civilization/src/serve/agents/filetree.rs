//! Watching an agent's container tree.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::filetree::client::request;
use diverge_sdk::civilization::endpoints::agents::filetree::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store::{self, agents};

/// Send the tree and its changes, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `NotFound`; the container started if it was not up, which failing is
/// the `Error`; else a snapshot of the whole tree, then every change
/// until the client cancels, the run ends, or the stream fails. The watch
/// is a file use for its whole length: it holds the container up, and the
/// idle clock counts from its end.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    drop(conn);
    let opened = match files::open_agent(civilization, &agent, diverge_sdk::civilization::lifecycle::Cause::Filetree).await {
        Ok(opened) => opened,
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
