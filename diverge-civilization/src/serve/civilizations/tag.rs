//! Tagging a remote civilization's record.

use diverge_sdk::civilization::endpoints::civilizations::tag::client::request;
use diverge_sdk::civilization::endpoints::civilizations::tag::server::response::Frame;
use diverge_sdk::civilization::grant::Tagging;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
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

/// `Forbidden` with no `tag` grant at all; `NotFound`; `Forbidden` for
/// a record the grants do not reach, or a tag the grant does not cover;
/// else the tags on the record, and the lists told.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::civilizations::holds_tagging(&standing, Tagging::Tag) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = store::civilizations::by_id(&mut tx, frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    let reported = record.report(civilization.live.civilization_connections(record.id).await);
    if !judge::civilizations::tagging(&standing, Tagging::Tag, &reported, &frame.tags) {
        return Ok(Frame::Forbidden);
    }
    store::civilizations::set_tags(&mut tx, record.id, &store::tags::with(&record.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::Civilizations);
    Ok(Frame::Tagged)
}
