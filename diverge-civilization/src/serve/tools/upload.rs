//! Uploading a file or a directory into a tool's
//! container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::upload::client::request;
use diverge_sdk::civilization::endpoints::tools::upload::server::response::Frame;
use diverge_sdk::civilization::grant::tools::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{reaches, resolve};
use crate::containers::StartError;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::files::What;
use crate::serve::{files, reply};
use crate::store;

/// Answer the upload and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let scope = Arc::new(scope);
    let answer = match serve(Arc::clone(&scope), frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `upload` grant at all; `NotFound` for a
/// template that is none, an owner it has no tool under, or a tool
/// gone since; `Forbidden` for a tool the grants do not reach;
/// else the tool's container deployed if it was down (see
/// [`files::open_tool`]), which failing is the `Error`, and
/// every file asked for on its own channel and landed at the
/// path, every parent made, and `Uploaded`; a file whose content ends
/// in an error is the `Error`, files landed before it staying. The
/// run is held up while they land.
async fn serve(scope: Arc<ScopeHandle>, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let (reference, path, what) = match &frame {
        request::Frame::File { tool, path, .. } => (tool, path, What::File),
        request::Frame::Directory { tool, path, files, .. } => (tool, path, What::Directory(files)),
    };
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools::holds(&standing, Over::Upload) {
        return Ok(Frame::Forbidden);
    }
    let Some((tool, _)) = resolve(&mut conn, civilization, reference, false).await? else {
        return Ok(Frame::NotFound);
    };
    let reached = reaches(&mut conn, civilization, &standing, Over::Upload, &tool).await?;
    drop(conn);
    if !reached {
        return Ok(Frame::Forbidden);
    }
    scope.allowed().await;
    let opened = match files::open_tool(civilization, tool.id, diverge_sdk::civilization::lifecycle::Cause::Upload).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => return Ok(Frame::NotFound),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    opened.touch();
    Ok(match files::upload(scope, &opened, path, what).await {
        Ok(()) => Frame::Uploaded,
        Err(error) => Frame::Error(reply::failure(&error)),
    })
}
