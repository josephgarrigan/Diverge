//! Disabling a provider: its runs taken down.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::disable::client::request;
use diverge_sdk::civilization::endpoints::providers::disable::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::civilization::lifecycle::Reason;

use crate::containers::lifecycle::End;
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

/// `NotFound`; else the record disabled, the book read again, and the
/// change taking effect — the dial stopped, a dial in refused, the
/// connection closed, every run on it ending as `provider_disabled`; the
/// lists told.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = store::providers::by_identity(&mut tx, &frame.identity, true).await? else {
        return Ok(Frame::NotFound);
    };
    store::providers::set_enabled(&mut tx, &record.identity, false).await?;
    tx.commit().await?;
    civilization.providers.reload(&civilization.store).await?;
    providers::reconcile(civilization, &record.identity, Some(End::Unexpected(Reason::ProviderDisabled))).await;
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Done)
}
