//! Deleting a compartment.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::postgres::compartments::delete::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{deletable, find};
use crate::civilization::{Civilization, Kind};
use crate::database;
use crate::serve::reply;
use crate::store;

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rules, in order:
///
/// 1. `NotFound` for a compartment that is on no record.
/// 2. `NotDeletable` for one a delete would not be allowed for now:
///    see [`Holds`](crate::store::postgres_compartments::Holds).
/// 3. `InUse` while a container holds a connection through it.
/// 4. Else the compartment gone: its record, and, once that is
///    committed, its database with everything in it and its role.
///
/// Only an `image` compartment is ever deletable here: an `instance`
/// goes with the agent or the tool it is of, and a `template` with its
/// template, an agent's or a tool's.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    // Rule 1.
    let Some(entry) = find(&mut tx, &frame.compartment, true).await? else {
        return Ok(Frame::NotFound);
    };
    let deletable = deletable(&mut tx, &entry).await?;
    // Rule 2.
    if !deletable {
        return Ok(Frame::NotDeletable);
    }
    // Rule 3.
    if civilization.live.connections_through(&entry.compartment).await != 0 {
        return Ok(Frame::InUse);
    }
    // Rule 4.
    database::remove(civilization, &mut tx, &entry.compartment).await?;
    tx.commit().await?;
    // The compartments' databases and roles go once their records
    // have. A drop that fails stays to be dropped, and the next one,
    // or the next start, finishes it: the delete is done either way.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Deleted)
}
