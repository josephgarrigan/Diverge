//! Getting one remote civilization's record.

use diverge_sdk::civilization::endpoints::civilizations::get::client::request;
use diverge_sdk::civilization::endpoints::civilizations::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store;

/// Answer the request and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the record as a list reports it.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(record) = store::civilizations::by_id(&mut conn, frame.id, false).await? else {
        return Ok(Frame::NotFound);
    };
    let reported = record.report(civilization.live.civilization_connections(record.id).await);
    Ok(Frame::Found(reported))
}
