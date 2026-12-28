//! Deleting a compartment.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::postgres::compartments::delete::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::delete::server::response::Frame;
use diverge_sdk::civilization::grant::postgres_compartments::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{deletable, find};
use crate::civilization::{Civilization, Kind};
use crate::database;
use crate::judge::filter::postgres_compartments::Facts;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rules, in order:
///
/// 1. `Forbidden` with no `delete` grant at all.
/// 2. `NotFound` for a compartment that is on no record.
/// 3. `Forbidden` for one the grants do not reach.
/// 4. `NotDeletable` for one a delete would not be allowed for now:
///    see [`Holds`](crate::store::postgres_compartments::Holds).
/// 5. `InUse` while a container holds a connection through it.
/// 6. Else the compartment gone: its record, and, once that is
///    committed, its database with everything in it and its role.
///
/// Only an `image` compartment is ever deletable here: an `instance`
/// goes with the agent or the tool it is of, and a `template` with its
/// template, an agent's or a tool's.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    // Rule 1.
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::postgres_compartments::holds(&standing, Over::Delete) {
        return Ok(Frame::Forbidden);
    }
    // Rule 2.
    let Some(entry) = find(&mut tx, &frame.compartment, true).await? else {
        return Ok(Frame::NotFound);
    };
    // Rule 3.
    let deletable = deletable(&mut tx, &entry).await?;
    if !judge::postgres_compartments::over(&standing, Over::Delete, &Facts { entry: &entry, deletable }) {
        return Ok(Frame::Forbidden);
    }
    // Rule 4.
    if !deletable {
        return Ok(Frame::NotDeletable);
    }
    // Rule 5.
    if civilization.live.connections_through(&entry.compartment).await != 0 {
        return Ok(Frame::InUse);
    }
    // Rule 6.
    database::remove(civilization, &mut tx, &entry.compartment).await?;
    tx.commit().await?;
    // The compartments' databases and roles go once their records
    // have. A drop that fails stays to be dropped, and the next one,
    // or the next start, finishes it: the delete is done either way.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Deleted)
}
