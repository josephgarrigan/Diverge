//! The seven requests over the database's compartments, served:
//! [`list`], [`get`], [`tag`], [`untag`], [`create`], [`connect`] and
//! [`delete`].
//!
//! A request names a compartment as the wire does, an agent in it
//! either way; [`find`] is that compartment's record, the agent named
//! by its template and index first, and [`deletable`] whether a delete
//! of it would be allowed now. [`admit`] is what the two requests that
//! reach a compartment from outside its container share: whether the
//! one named is on record, or could be made, and whether the grants
//! reach it either way.

use chrono::Utc;
use diverge_sdk::civilization::endpoints::postgres::compartments::{Compartment, Kind};
use diverge_sdk::civilization::grant::postgres_compartments::Over;
use sqlx::PgConnection;

use crate::database;
use crate::judge::filter::postgres_compartments::Facts;
use crate::judge::{self, Standing};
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

/// Why a request from outside its container may not act on the
/// compartment it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// It is on no record, and what it would be of is not there.
    NotFound,
    /// The grants do not reach it.
    Forbidden,
}

/// Whether `action` may be done over the compartment a request names,
/// which may not be made yet: what a create and a connect ask alike.
/// The rules, in order:
///
/// 1. **A compartment on record is judged as it is**, whatever it was
///    of, that being gone or not: [`Admitted::Recorded`], or
///    [`Refused::Forbidden`] where the grants do not reach it.
/// 2. **One on no record is `NotFound` where what it would be of is
///    not there**: an agent or a tool the request names that is none,
///    and whatever [`kind_of`](database::kind_of) finds nothing for.
/// 3. **Else it is judged as the compartment it would be**: of that
///    kind, made now, carrying no tag — so a grant that reaches by tag
///    alone reaches no compartment unmade. [`Admitted::Unmade`], or
///    [`Refused::Forbidden`].
///
/// That a grant holds the action at all is the caller's to have seen.
pub async fn admit(
    conn: &mut PgConnection,
    standing: &Standing,
    action: Over,
    named: &Compartment,
) -> Result<Result<Admitted, Refused>, store::Error> {
    // Rule 2: a name that names nothing.
    let Some(compartment) = database::canonical_of(conn, named).await? else {
        return Ok(Err(Refused::NotFound));
    };
    let role = database::role_of(&compartment);
    // Rule 1.
    if let Some(entry) = postgres_compartments::by_role(conn, &role, false).await? {
        let deletable = deletable(conn, &entry).await?;
        return Ok(match judge::postgres_compartments::over(standing, action, &Facts { entry: &entry, deletable }) {
            true => Ok(Admitted::Recorded(entry)),
            false => Err(Refused::Forbidden),
        });
    }
    // Rule 2.
    let Some(kind) = database::kind_of(conn, &compartment).await? else {
        return Ok(Err(Refused::NotFound));
    };
    // Rule 3.
    let entry = Entry {
        role,
        compartment,
        kind,
        tags: Vec::new(),
        created: Utc::now(),
    };
    let deletable = deletable(conn, &entry).await?;
    Ok(match judge::postgres_compartments::over(standing, action, &Facts { entry: &entry, deletable }) {
        true => Ok(Admitted::Unmade(entry.compartment, kind)),
        false => Err(Refused::Forbidden),
    })
}
