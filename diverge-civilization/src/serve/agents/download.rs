//! Downloading a file or a directory out of an agent's container.

use std::sync::Arc;

use diverge_sdk::civilization::download::Chunk;
use diverge_sdk::civilization::endpoints::agents::download::client::request;
use diverge_sdk::civilization::endpoints::agents::download::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::content;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store::{self, agents};
use crate::transfers::{Fail, Source};

/// Send what is at the path and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `NotFound`; the container started if it was not up, which failing is
/// the `Error`; `NotFound` for a path at which nothing is; else every
/// file at the path as chunks.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    drop(conn);
    if content::inside(&frame.path).is_err() {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    }
    let opened = match files::open_agent(civilization, &agent, diverge_sdk::civilization::lifecycle::Cause::Download).await {
        Ok(opened) => opened,
        Err(error) => {
            reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    opened.touch();
    let source = Source(opened.clone());
    let outcome = files::download(scope, &source, &frame.path, &|scope, path, body| {
        Box::pin(async move {
            reply::reply(scope, &Frame::Chunk(Chunk { path: path.to_vec(), body })).await;
        })
    })
    .await;
    match outcome {
        Ok(()) => {}
        Err(Fail::NotFound) => reply::reply(scope, &Frame::NotFound).await,
        Err(fail) => reply::reply(scope, &Frame::Error(reply::failure(&fail))).await,
    }
    Ok(())
}
