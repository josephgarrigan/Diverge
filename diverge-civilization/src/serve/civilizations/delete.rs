//! Deleting a remote civilization's record.

use diverge_sdk::civilization::endpoints::civilizations::delete::client::request;
use diverge_sdk::civilization::endpoints::civilizations::delete::server::response::Frame;
use diverge_sdk::civilization::grant::civilizations::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the request and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `delete` grant at all; `NotFound`; `Forbidden` for
/// a record the grants do not reach; else the record gone, every
/// connection open to it closed, and the lists told.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::civilizations::holds(&standing, Over::Delete) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = store::civilizations::by_id(&mut tx, frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    let reported = record.report(civilization.live.civilization_connections(record.id).await);
    if !judge::civilizations::over(&standing, Over::Delete, &reported) {
        return Ok(Frame::Forbidden);
    }
    store::civilizations::delete(&mut tx, record.id).await?;
    tx.commit().await?;
    crate::civilizations::reconcile(civilization, record.id, None).await;
    civilization.live.changed(Kind::Civilizations);
    Ok(Frame::Deleted)
}
