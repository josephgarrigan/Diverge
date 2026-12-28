//! Enabling a provider.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::enable::client::request;
use diverge_sdk::civilization::endpoints::providers::enable::server::response::Frame;
use diverge_sdk::civilization::grant::providers::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use crate::providers;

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

/// `Forbidden` with no `enable` grant at all; `NotFound`; `Forbidden`
/// for a record the grants do not reach; else the record
/// enabled, the book read again, and the
/// change taking effect — dialled again when outgoing, admitted again when incoming; the lists told.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::providers::holds(&standing, Over::Enable) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = store::providers::by_identity(&mut tx, &frame.identity, true).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::providers::over(&standing, Over::Enable, &record) {
        return Ok(Frame::Forbidden);
    }
    store::providers::set_enabled(&mut tx, &record.identity, true).await?;
    tx.commit().await?;
    civilization.providers.reload(&civilization.store).await?;
    providers::reconcile(civilization, &record.identity, None).await;
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Done)
}
