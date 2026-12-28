//! The remote civilizations kept as their records say, and a connection to
//! one picked for a use.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;

use super::{Fail, Remote};
use crate::civilization::Civilization;
use crate::pool::Picked;
use crate::store::civilizations::Record;
use crate::store::{self, civilizations};

/// A connection to the remote civilization `record` names, picked for one
/// use: what it opens its scope on. The rules:
///
/// 1. **Picked, never dialled.** The connection is one of the
///    record's pool — see [`Remote`] and [`pool`](crate::pool) for
///    which — and is shared with whatever else is open on it. Only
///    while the pool is in bootstrap is one opened for the use, by the
///    pool.
/// 2. **A use never makes a pool.** A record with no address has
///    none, [`Fail::NoAddress`]; one whose pool is gone — deleted a
///    moment ago — or has no connection to give is [`Fail::Down`],
///    with why, at once.
/// 3. **Held until the use's scope is open**: see [`Picked`]. The
///    scope is then what keeps the connection, and ending the scope —
///    answered, cancelled, or let go — is how the use ends. No use
///    closes a connection.
/// 4. **A connection lost ends every use on it**, each as its own
///    scope ending.
pub async fn pick(civilization: &Arc<Civilization>, record: &Record) -> Result<Picked, Fail> {
    // Rule 2.
    if record.address.is_empty() {
        return Err(Fail::NoAddress);
    }
    let Some(remote) = civilization.live.remote(record.id).await else {
        return Err(Fail::Down("its record was deleted".to_string()));
    };
    remote.pool.pick().await.map_err(|down| Fail::Down(down.0))
}

/// The connection numbered `number` to the remote civilization of `record`,
/// where it is still open: see [`Pool::pick_number`](crate::pool::Pool::pick_number).
/// `None` where it has left, or the record's civilization is kept no more.
pub async fn pick_number(civilization: &Arc<Civilization>, record: &Record, number: u64) -> Option<Picked> {
    civilization.live.remote(record.id).await?.pool.pick_number(number).await
}

/// Begin every remote civilization a record with an address names: what the
/// civilization does once at start.
pub async fn start_all(civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let records = {
        let mut conn = civilization.store.acquire().await?;
        civilizations::all(&mut conn).await?
    };
    for record in records.iter().filter(|record| !record.address.is_empty()) {
        keep(civilization, record).await;
    }
    Ok(())
}

/// End every remote civilization: the civilization is stopping.
pub async fn stop_all(civilization: &Arc<Civilization>) {
    for remote in civilization.live.drain_remotes().await {
        remote.end(civilization).await;
    }
}

/// The remote of `record`, which has an address: the one the civilization
/// has, or one begun now.
async fn keep(civilization: &Arc<Civilization>, record: &Record) -> Arc<Remote> {
    civilization.live.keep_remote(record.id, || Remote::start(civilization, record)).await
}

/// A change to the record `id`, committed, taking effect on its
/// connections. The rules:
///
/// 0. **One at a time, off the record as it stands.** The record is
///    read here, after the change was committed, by one change at a
///    time: so of two changes to one record, whichever is applied
///    last applied the record as it is. Where the store cannot be
///    read, `known` is applied in its place: the record as whoever
///    changed it left it, `None` for one it deleted.
/// 1. **No record, or one with no address, has no remote.** The
///    remote is taken out of what is live first, so no use picks a
///    connection of it from then, and then every connection to it is
///    closed: whatever is open on one ends as on a socket that
///    dropped. A connection being dialled meanwhile finds the pool
///    closed, and is closed.
/// 2. **A record with an address has one**, begun where the civilization
///    had none: the record was just added, or just given an address.
/// 3. **A changed address is where the next connection is dialled**,
///    and those dialled at the one before are retired: see
///    [`Remote::readdress`].
pub async fn reconcile(civilization: &Arc<Civilization>, id: CivilizationId, known: Option<Record>) {
    // Rule 0.
    let _one = civilization.live.reconciling.lock().await;
    let record = match civilization.store.acquire().await {
        Ok(mut conn) => civilizations::by_id(&mut conn, id, false).await,
        Err(error) => Err(error),
    };
    let record = record.unwrap_or(known);
    match record.as_ref().filter(|record| !record.address.is_empty()) {
        // Rule 1.
        None => {
            if let Some(remote) = civilization.live.drop_remote(id).await {
                remote.end(civilization).await;
            }
        }
        // Rules 2 and 3.
        Some(record) => keep(civilization, record).await.readdress(&record.address).await,
    }
}
