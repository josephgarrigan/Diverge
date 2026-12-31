//! Downloading a file or a directory out of a tool's
//! container.

use std::sync::Arc;

use diverge_sdk::civilization::download::Chunk;
use diverge_sdk::civilization::endpoints::tools::download::client::request;
use diverge_sdk::civilization::endpoints::tools::download::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{resolve};
use crate::containers::StartError;
use crate::content;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store;
use crate::transfers::{Fail, Source};

/// Send what is at the path and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `NotFound` for a template that is none, an owner it has no tool under,
/// a tool gone since, or a path at which nothing is; else the tool's
/// container deployed if it was down (see [`files::open_tool`]), which
/// failing is the `Error`, and every file at the path as chunks, the run
/// held up while they are sent.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    drop(conn);
    if content::inside(&frame.path).is_err() {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    }
    let opened = match files::open_tool(civilization, tool.id, diverge_sdk::civilization::lifecycle::Cause::Download).await {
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
    opened.touch();
    let source = Source(opened);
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
