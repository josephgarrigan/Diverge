//! Deleting a provider's record.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::delete::client::request;
use diverge_sdk::civilization::endpoints::providers::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use crate::providers;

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

/// `NotFound`; `Enabled` while the record is enabled, since a delete
/// stops no work; `InUse` while a live tool template names the provider
/// in what it exposes; else the record gone, the book read again, and the
/// lists told. The row is held for the transaction, so no template naming
/// it lands between the check and the delete.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = store::providers::by_identity(&mut tx, &frame.identity, true).await? else {
        return Ok(Frame::NotFound);
    };
    if record.enabled {
        return Ok(Frame::Enabled);
    }
    if store::providers::in_use(&mut tx, &record.identity).await? {
        return Ok(Frame::InUse);
    }
    store::providers::delete(&mut tx, &record.identity).await?;
    tx.commit().await?;
    civilization.providers.reload(&civilization.store).await?;
    providers::reconcile(civilization, &record.identity, None).await;
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Deleted)
}
