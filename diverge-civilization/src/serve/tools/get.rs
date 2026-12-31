//! Getting one tool.

use diverge_sdk::civilization::endpoints::tools::get::client::request;
use diverge_sdk::civilization::endpoints::tools::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{load, resolve};
use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tool as a list reports it, its template's
/// arguments with it exactly when the request's `arguments` is `true`.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        return Ok(Frame::NotFound);
    };
    let Some(loaded) = load(&mut conn, civilization, &tool).await? else {
        return Ok(Frame::NotFound);
    };
    let mut reported = loaded.report(&tool, frame.arguments);
    reported.exposures = civilization.exposures.shown(tool.id).await;
    Ok(Frame::Found(reported))
}
