//! Uploading a file or a directory into an agent's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::upload::client::request;
use diverge_sdk::civilization::endpoints::agents::upload::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::files::What;
use crate::serve::{files, reply};
use crate::store::{self, agents};

/// Answer the upload and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let scope = Arc::new(scope);
    let answer = match serve(Arc::clone(&scope), frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; the container started if it was not up, which failing is
/// the `Error`; else every file asked for on its own channel and landed
/// at the path, every parent made, and `Uploaded`; a file whose content
/// ends in an error is the `Error`, files landed before it staying.
async fn serve(scope: Arc<ScopeHandle>, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let (reference, path, what) = match &frame {
        request::Frame::File { agent, path, .. } => (agent, path, What::File),
        request::Frame::Directory { agent, path, files, .. } => (agent, path, What::Directory(files)),
    };
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, reference, false).await? else {
        return Ok(Frame::NotFound);
    };
    drop(conn);
    let opened = match files::open_agent(civilization, &agent, diverge_sdk::civilization::lifecycle::Cause::Upload).await {
        Ok(opened) => opened,
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    let outcome = files::upload(scope, &opened, path, what).await;
    Ok(match outcome {
        Ok(()) => Frame::Uploaded,
        Err(error) => Frame::Error(reply::failure(&error)),
    })
}
