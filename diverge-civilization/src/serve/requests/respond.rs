//! Answering a request made of the caller.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::requests::respond::client::request;
use diverge_sdk::civilization::endpoints::requests::respond::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{eligible, named};
use crate::civilization::{Civilization, Kind};
use crate::judge::{Standing, Who};
use crate::requests::{Answered, Party};
use crate::serve::reply;
use crate::store;

/// Answer, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rules:
///
/// 1. `Forbidden` for an account that is one no more. No grant is
///    asked.
/// 2. **Made of the caller.** `NotFound` where no request of the id is
///    pending with its creator's scope open, or one is and is not made
///    of the caller, judged as a list judges it, by
///    [`eligible`]. Which of them it was is not said.
/// 3. `NotRespondable` where it takes no answer; it stands as it did.
/// 4. **Taken, once.** The row is taken —
///    [`take`](store::requests::take), one statement — and the answer,
///    with who gave it, sent back to the creator's scope. Where another
///    answer took the row first, or the creator's scope ended between,
///    `NotFound`.
/// 5. `Responded`, every list told.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let party = Party::of(&who);
    let mut conn = civilization.store.acquire().await?;
    // Rule 1.
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    // Rule 2.
    let Some(pending) = store::requests::by_id(&mut conn, &frame.id).await? else {
        return Ok(Frame::NotFound);
    };
    let Some(asker) = civilization.live.requests.get(&pending.id).await else {
        return Ok(Frame::NotFound);
    };
    if !eligible(&mut conn, civilization, &party, &pending.to, &asker.standing).await? {
        return Ok(Frame::NotFound);
    }
    // Rule 3.
    if !pending.respondable {
        return Ok(Frame::NotRespondable);
    }
    let Some(from) = named(&mut conn, &party, &standing).await? else {
        return Ok(Frame::NotFound);
    };
    // Rule 4.
    if store::requests::take(&mut conn, &pending.id).await?.is_none() {
        return Ok(Frame::NotFound);
    }
    drop(conn);
    let heard = asker.answer(Answered { response: frame.response, from }).await;
    // Rule 5.
    civilization.live.changed(Kind::Requests);
    Ok(if heard { Frame::Responded } else { Frame::NotFound })
}
