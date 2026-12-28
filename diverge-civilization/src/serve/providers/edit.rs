//! Editing a provider's record.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::providers::Direction;
use diverge_sdk::civilization::endpoints::providers::edit::client::request;
use diverge_sdk::civilization::endpoints::providers::edit::server::response::Frame;
use diverge_sdk::civilization::grant::providers::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::civilization::lifecycle::Reason;

use crate::containers::lifecycle::End;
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

/// The rules:
///
/// 1. **Judged.** `Forbidden` with no `edit` grant at all; `NotFound`
///    for an identity no record has; `Forbidden` for a record the
///    grants do not reach.
/// 2. **Given replaces, absent leaves.** A `description` given is
///    written over the record's.
/// 3. **`ips`.** Given for an incoming record, they replace its `ips`
///    — `null`, any IP. Given for an outgoing record, as a value or as
///    `null`, the answer is the error, and nothing is written. The
///    direction itself, and an outgoing record's address, are no
///    member of the request.
/// 4. **Told.** The record written and the book read again, the lists
///    are told, and the answer is `Edited`: it waits on no provider.
/// 5. **A connection, closed.** Each connection the provider dialled
///    in on from an IP the record no longer admits is closed, every
///    run that rides it ending as `provider_edited` first, through
///    [`reconcile`](providers::reconcile). No other edit closes a
///    connection, and an outgoing provider's is never closed by one.
/// 6. **A connection, kept.** Every other connection stays, and
///    every run on it goes on: nothing on it is the record's to
///    change.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::providers::holds(&standing, Over::Edit) {
        return Ok(Frame::Forbidden);
    }
    let Some(kept) = store::providers::by_identity(&mut tx, &frame.identity, true).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::providers::over(&standing, Over::Edit, &kept) {
        return Ok(Frame::Forbidden);
    }
    let mut record = kept;
    // Rule 2.
    if let Some(description) = frame.description {
        record.description = description;
    }
    // Rule 3.
    if let Some(ips) = frame.ips {
        match &mut record.direction {
            Direction::Incoming { ips: kept } => *kept = ips,
            Direction::Outgoing { .. } => {
                return Ok(Frame::Error(reply::failure(&"`ips` are an incoming provider's: this provider is outgoing, and has none to edit")));
            }
        }
    }
    store::providers::edit(&mut tx, &record).await?;
    tx.commit().await?;
    civilization.providers.reload(&civilization.store).await?;
    // Rules 5 and 6: read after the book, so a connection that joins
    // meanwhile either is found there or finds the new record itself
    // — see `accepted`.
    providers::reconcile(civilization, &record.identity, Some(End::Unexpected(Reason::ProviderEdited))).await;
    // Rule 4.
    civilization.live.changed(Kind::Providers);
    Ok(Frame::Edited)
}
