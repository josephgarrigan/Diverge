//! Adding a provider's record.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::add::client::request;
use diverge_sdk::civilization::endpoints::providers::add::server::response::Frame;
use diverge_sdk::civilization::grant::providers::Make;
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

/// `Forbidden` with no `add` grant; `Exists` for an identity a record
/// has; else the record kept,
/// its tags sorted, the book read again, an enabled outgoing one
/// dialled, and the lists told.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::providers::make(&standing, Make::Add) {
        return Ok(Frame::Forbidden);
    }
    let record = store::providers::Record {
        identity: frame.identity,
        direction: frame.direction,
        enabled: frame.enabled.unwrap_or(true),
        description: frame.description.unwrap_or_default(),
        tags: store::tags::with(&[], &frame.tags),
        created: chrono::Utc::now(),
        creator: standing.creator.clone(),
    };
    if !store::providers::create(&mut conn, &record).await? {
        return Ok(Frame::Exists);
    }
    drop(conn);
    civilization.providers.reload(&civilization.store).await?;
    providers::reconcile(civilization, &record.identity, None).await;
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Added)
}
