//! Deleting a remote civilization's record.

use diverge_sdk::civilization::endpoints::civilizations::delete::client::request;
use diverge_sdk::civilization::endpoints::civilizations::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store;

/// Answer the request and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the record gone, every connection open to it closed,
/// and the lists told.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = store::civilizations::by_id(&mut tx, frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    store::civilizations::delete(&mut tx, record.id).await?;
    tx.commit().await?;
    crate::civilizations::reconcile(civilization, record.id, None).await;
    civilization.live.changed(Kind::Civilizations);
    Ok(Frame::Deleted)
}
