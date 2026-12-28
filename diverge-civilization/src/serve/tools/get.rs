//! Getting one tool.

use diverge_sdk::civilization::endpoints::tools::get::client::request;
use diverge_sdk::civilization::endpoints::tools::get::server::response::Frame;
use diverge_sdk::civilization::grant::tools::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{load, resolve};
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all; `NotFound`; `Forbidden` for
/// a tool the grants do not reach; `Forbidden` for a request whose
/// `arguments` is `true` and a tool no `arguments` grant reaches; else
/// the tool as a list reports it, its template's arguments with it
/// exactly when the request's `arguments` is `true`.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        return Ok(Frame::NotFound);
    };
    let Some(loaded) = load(&mut conn, civilization, &tool).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::tools::over(&standing, Over::Get, &loaded.facts(&tool)) {
        return Ok(Frame::Forbidden);
    }
    if frame.arguments && !judge::tools::over(&standing, Over::Arguments, &loaded.facts(&tool)) {
        return Ok(Frame::Forbidden);
    }
    let mut reported = loaded.report(&tool, frame.arguments);
    reported.exposures = civilization.exposures.shown(tool.id).await;
    Ok(Frame::Found(reported))
}
