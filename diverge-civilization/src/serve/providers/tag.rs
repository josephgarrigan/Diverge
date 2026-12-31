//! Tagging a provider's record.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::tag::client::request;
use diverge_sdk::civilization::endpoints::providers::tag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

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

/// `NotFound`; else the tags on the record, the book read again, and the
/// lists told.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = store::providers::by_identity(&mut tx, &frame.identity, true).await? else {
        return Ok(Frame::NotFound);
    };
    store::providers::set_tags(&mut tx, &record.identity, &store::tags::with(&record.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.providers.reload(&civilization.store).await?;
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Tagged)
}
