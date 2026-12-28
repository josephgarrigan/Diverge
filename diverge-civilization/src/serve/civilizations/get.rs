//! Getting one remote civilization's record.

use diverge_sdk::civilization::endpoints::civilizations::get::client::request;
use diverge_sdk::civilization::endpoints::civilizations::get::server::response::Frame;
use diverge_sdk::civilization::grant::civilizations::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the request and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all; `NotFound`; `Forbidden` for a
/// record the grants do not reach; else the record as a list reports it.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::civilizations::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = store::civilizations::by_id(&mut conn, frame.id, false).await? else {
        return Ok(Frame::NotFound);
    };
    let reported = record.report(civilization.live.civilization_connections(record.id).await);
    if !judge::civilizations::over(&standing, Over::Get, &reported) {
        return Ok(Frame::Forbidden);
    }
    Ok(Frame::Found(reported))
}
