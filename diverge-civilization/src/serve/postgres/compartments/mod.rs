//! The seven requests over the database's compartments, served:
//! [`list`], [`get`], [`tag`], [`untag`], [`create`], [`connect`] and
//! [`delete`].
//!
//! A request names a compartment as the wire does, an agent in it
//! either way; [`find`] is that compartment's record, the agent named
//! by its template and index first, and [`deletable`] whether a delete
//! of it would be allowed now. [`admit`] is what the two requests that
//! reach a compartment from outside its container share: whether the
//! one named is on record, or could be made.

use diverge_sdk::civilization::endpoints::postgres::compartments::{Compartment, Kind};
use sqlx::PgConnection;

use crate::database;
use crate::store::postgres_compartments::{self, Entry, Holds};
use crate::store;

pub mod connect;
pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;

/// The record of the compartment a request names, if it is on record.
/// With `lock`, its row is locked for the transaction.
pub async fn find(conn: &mut PgConnection, compartment: &Compartment, lock: bool) -> Result<Option<Entry>, store::Error> {
    let Some(compartment) = database::canonical_of(conn, compartment).await? else {
        return Ok(None);
    };
    postgres_compartments::by_role(conn, &database::role_of(&compartment), lock).await
}

/// Whether a delete of the compartment would be allowed now,
/// connections apart.
pub async fn deletable(conn: &mut PgConnection, entry: &Entry) -> Result<bool, store::Error> {
    Ok(Holds::load(conn).await?.deletable(entry))
}

/// A compartment a request from outside its container may act on.
#[derive(Debug, Clone)]
pub enum Admitted {
    /// It is on record: its entry.
    Recorded(Entry),
    /// It is on no record, and what it would be of is there: the
    /// compartment as the civilization names it, and its kind.
    Unmade(Compartment, Kind),
}

/// The compartment a request names, which may not be made yet: what a
/// create and a connect ask alike; `None` where there is none and none
/// can be made. The rules, in order:
///
/// 1. **A compartment on record is taken as it is**, whatever it was of,
///    that being gone or not: [`Admitted::Recorded`].
/// 2. **One on no record is none where what it would be of is not
///    there**: an agent or a tool the request names that is none, and
///    whatever [`kind_of`](database::kind_of) finds nothing for.
/// 3. **Else it is the compartment it would be**:
///    [`Admitted::Unmade`].
pub async fn admit(conn: &mut PgConnection, named: &Compartment) -> Result<Option<Admitted>, store::Error> {
    // Rule 2: a name that names nothing.
    let Some(compartment) = database::canonical_of(conn, named).await? else {
        return Ok(None);
    };
    // Rule 1.
    if let Some(entry) = postgres_compartments::by_role(conn, &database::role_of(&compartment), false).await? {
        return Ok(Some(Admitted::Recorded(entry)));
    }
    // Rules 2 and 3.
    Ok(database::kind_of(conn, &compartment).await?.map(|kind| Admitted::Unmade(compartment, kind)))
}
