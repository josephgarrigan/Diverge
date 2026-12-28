//! Adding a remote civilization's record: one account of ours on it.

use diverge_sdk::civilization::endpoints::civilizations::add::client::request;
use diverge_sdk::civilization::endpoints::civilizations::add::server::response::Frame;
use diverge_sdk::civilization::grant::civilizations::Make;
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

/// `Forbidden` with no `add` grant; `Exists`, with the ID, for a record of the ID what the
/// request reaches and as whom hash to — see
/// [`CivilizationId::of`](diverge_sdk::civilization::endpoints::civilizations::CivilizationId::of)
/// — and nothing of that record changed, its address neither;
/// else the record kept under that ID, with the address as it was
/// given — where it has one, connections to it are kept from now:
/// see [`reconcile`](crate::civilizations::reconcile); an address that is
/// wrong is a record with none open, and why is the failure of
/// whatever uses it — its tags sorted, the lists told,
/// and `Added` with the ID.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::civilizations::make(&standing, Make::Add) {
        return Ok(Frame::Forbidden);
    }
    let new = store::civilizations::New {
        description: frame.description.unwrap_or_default(),
        civilization: frame.civilization,
        identity: frame.identity,
        address: frame.address,
        tags: store::tags::with(&[], &frame.tags),
        created: chrono::Utc::now(),
        creator: standing.creator.clone(),
    };
    let (id, added) = store::civilizations::create(&mut conn, &new).await?;
    if !added {
        return Ok(Frame::Exists(id));
    }
    let known = store::civilizations::by_id(&mut conn, id, false).await.ok().flatten();
    drop(conn);
    crate::civilizations::reconcile(civilization, id, known).await;
    civilization.live.changed(Kind::Civilizations);
    Ok(Frame::Added(id))
}
