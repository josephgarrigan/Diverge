//! A compartment as it is live: the password in memory, the role and
//! its database made once per civilization life, and made again when a
//! connection finds them not as made; its roles, made the same way;
//! and its drop.

use std::future::Future;
use std::sync::Arc;

use diverge_sdk::container_proxy::inside;
use diverge_sdk::civilization::endpoints::postgres::compartments::Compartment;
use rand::Rng as _;
use sqlx::PgConnection;
use tokio::sync::Mutex;

use diverge_sdk::civilization::endpoints::postgres::compartments::Kind as Of;

use super::{Target, kind_of, lock_key, member_of, provision, reached, role_of, tool_template};
use crate::containers::Key;
use crate::civilization::{Civilization, Kind};
use crate::store::{self, Store, agents, postgres_compartments, tools};

/// One role, live — a compartment's own, or one of the compartment's
/// roles: its name, the password the civilization minted for this civilization's
/// life, and how many times it has been made since the start, `0`
/// being never. One per role, whichever connection asks: a role two
/// containers reach has one password, or each would take the other's
/// away.
#[derive(Debug)]
pub struct Scope {
    /// The role. A compartment's owner's is also the name of its
    /// database, which every role of the compartment connects to.
    pub role: String,
    /// The password, hex of thirty-two random bytes; in memory only.
    pub password: String,
    made: Mutex<u64>,
}

impl Scope {
    /// A role not yet made this civilization life, with a fresh password.
    pub fn new(role: String) -> Scope {
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        Scope {
            role,
            password: hex::encode(bytes),
            made: Mutex::new(0),
        }
    }

    /// The role made, by `make`, unless it has been made since the
    /// making the caller saw, `seen`, which is `0` for a caller that saw
    /// none: the generation after. The rules:
    ///
    /// 1. **One making at a time.** Every caller waits its turn; one
    ///    whose `seen` is behind the generation by then finds the role
    ///    made and makes nothing. A hundred first connections make it
    ///    once, and a hundred that found it broken make it again once.
    /// 2. **A making that fails leaves the generation as it was**, and
    ///    the next caller tries again.
    pub async fn made<F, Fut>(&self, seen: u64, make: F) -> Result<u64, Refusal>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<(), Refusal>>,
    {
        let mut generation = self.made.lock().await;
        if *generation != seen {
            return Ok(*generation);
        }
        make().await?;
        *generation += 1;
        Ok(*generation)
    }
}

/// Why a container was given no compartment.
#[derive(Debug)]
pub enum Refusal {
    /// There is no such database: a container whose image's scope is
    /// `template` named `instance`, or what a compartment made from
    /// outside its container would be of is not there. Told as
    /// Postgres tells a database that does not exist.
    Absent(String),
    /// The compartment could not be made: a record gone, a role that
    /// cannot provision, the store.
    Failed(String),
}

impl Refusal {
    /// Why, in a sentence, whichever it is.
    pub fn why(self) -> String {
        match self {
            Refusal::Absent(why) | Refusal::Failed(why) => why,
        }
    }
}

/// The compartment the container's connection reaches, made if it was
/// not this civilization life: what the container reaches looked up, the
/// compartment the database names taken — or refused, where the
/// container has none — and made, by [`provisioned`], with the
/// container's own row looked for where it is a tool's.
/// Only the compartment named is made: the container's other two are
/// left as they are, made or not.
pub async fn scope(civilization: &Civilization, key: Key, wanted: inside::Scope, seen: u64) -> Result<(Arc<Scope>, u64, Compartment), Refusal> {
    let failed = |error: store::Error| Refusal::Failed(error.to_string());
    let reached = {
        let mut conn = civilization.store.acquire().await.map_err(failed)?;
        reached(&mut conn, key)
            .await
            .map_err(failed)?
            .ok_or_else(|| Refusal::Failed("the container's record is gone".to_string()))?
    };
    let Some(compartment) = reached.of(wanted).cloned() else {
        return Err(Refusal::Absent(format!(
            "database \"{}\" does not exist: a tool whose image's scope is `template` runs for no one agent, and has `template` and `image` alone",
            wanted.name()
        )));
    };
    let (scope, generation) = provisioned(civilization, &compartment, reached.kind, Some(key), seen).await?;
    Ok((scope, generation, compartment))
}

/// The compartment's role, live, the compartment made if it was not
/// this civilization life: the civilization's role checked able, the compartment
/// put on record, and the statements run once — a pool opening many
/// connections at once waits on the first. The one making there is,
/// whoever asks: a container's first connection, a client's, or a
/// create. The rules:
///
/// 1. **A tool template's lock is taken first**, for the
///    transaction, where the compartment is that template's
///    `template` or a tool of its `instance`
///    ([`tool_template`]): a removal of a tool of the template —
///    see [`remove`](crate::containers::remove) — and the template's own
///    delete hold the same lock, so a tool's compartment is never made
///    after its row is gone, nor a template's after the template.
/// 2. **A container makes one only while its row is there**
///    (`container`, the one that asks): gone, the making is refused. A tool's is
///    looked for under its template's lock, and an agent's under the
///    compartment's own, which the agent's delete holds from taking the
///    compartment off record until it commits: so an agent's
///    compartment is never made after the agent is gone.
/// 3. **One asked for from outside its container** (`container` is
///    `None`) is on record, or what it is of is there, by [`kind_of`]:
///    both looked for here, under the compartment's own lock, whatever
///    the caller found before. Neither, it is
///    [`Absent`](Refusal::Absent).
/// 4. **A compartment made since the making the caller saw is found,
///    and nothing is looked for**: it is on record, and stays so until
///    it is removed, which forgets it here. A caller that found it not
///    as made — its password refused — passes the generation it was
///    given, and it is made again, once: see [`Scope::made`].
pub async fn provisioned(civilization: &Civilization, compartment: &Compartment, kind: Of, container: Option<Key>, seen: u64) -> Result<(Arc<Scope>, u64), Refusal> {
    let failed = |error: store::Error| Refusal::Failed(error.to_string());
    let scope = civilization.live.scope(role_of(compartment)).await;
    let generation = scope
        .made(seen, || async {
            let mut conn = civilization.store.acquire().await.map_err(failed)?;
            let made = make(&mut conn, compartment, kind, container, &scope, &civilization.database).await;
            // Released whichever way the making went. A connection that
            // could not release it is closed, which releases it, rather
            // than given back to the pool holding it.
            if provision::unlock(&mut conn, &scope.role).await.is_err() {
                conn.close_on_drop();
            }
            made?;
            civilization.live.changed(Kind::PostgresCompartments);
            Ok(())
        })
        .await?;
    Ok((scope, generation))
}

/// One of the compartment's roles, live, made if it was not since the
/// making the caller saw: `name`, which the caller has checked by
/// [`role_error`](diverge_sdk::container_proxy::inside::role_error),
/// of the compartment whose role is `owner`, made already. The rules:
///
/// 1. **Made once among every connection that asks**, and again once
///    when a connection finds its password refused: see
///    [`Scope::made`].
/// 2. **Never made while its compartment is dropped.** The making holds
///    the compartment's lock shared, which a compartment's making and
///    drop hold alone, and is refused when the compartment is off
///    record or still to be dropped.
/// 3. **Made in one transaction**, under its own lock: see
///    [`provision::member`].
pub async fn member_provisioned(civilization: &Civilization, owner: &Scope, name: &str, seen: u64) -> Result<(Arc<Scope>, u64), Refusal> {
    let failed = |error: store::Error| Refusal::Failed(error.to_string());
    let scope = civilization.live.scope(member_of(&owner.role, name)).await;
    let generation = scope
        .made(seen, || async {
            let mut conn = civilization.store.acquire().await.map_err(failed)?;
            let mut tx = sqlx::Connection::begin(&mut *conn).await.map_err(|error| failed(error.into()))?;
            // Rule 2.
            provision::lock_shared_for_transaction(&mut tx, &owner.role).await.map_err(failed)?;
            if postgres_compartments::by_role(&mut tx, &owner.role, false).await.map_err(failed)?.is_none()
                || postgres_compartments::is_dropping(&mut tx, &owner.role).await.map_err(failed)?
            {
                return Err(Refusal::Failed("the compartment is being removed".to_string()));
            }
            // Rule 3.
            provision::lock_for_transaction(&mut tx, &scope.role).await.map_err(failed)?;
            provision::member(&mut tx, &owner.role, &scope.role, &scope.password).await.map_err(failed)?;
            tx.commit().await.map_err(|error| failed(error.into()))?;
            Ok(())
        })
        .await?;
    Ok((scope, generation))
}

/// The making of [`provisioned`], on one connection, the rules checked
/// in its transaction and the compartment's lock taken there, after
/// the template's, the order a removal takes them in; the
/// record and the role committed; then the database made, which no
/// transaction may hold. A compartment still to be dropped is dropped
/// first, under the lock, and the making begun again, so that what is
/// made is never what a drop pending since before it then takes. The
/// lock is the caller's to release.
async fn make(conn: &mut PgConnection, compartment: &Compartment, kind: Of, container: Option<Key>, scope: &Scope, target: &Target) -> Result<(), Refusal> {
    let failed = |error: store::Error| Refusal::Failed(error.to_string());
    loop {
        let mut tx = sqlx::Connection::begin(&mut *conn).await.map_err(|error| failed(error.into()))?;
        provision::capable(&mut tx).await.map_err(failed)?.map_err(Refusal::Failed)?;
        // Rule 1.
        if let Some(template) = tool_template(compartment) {
            tools::lock(&mut tx, template).await.map_err(failed)?;
        }
        // Rule 2.
        if let Some(Key::Tool(id)) = container {
            if tools::by_id(&mut tx, id, false).await.map_err(failed)?.is_none() {
                return Err(Refusal::Failed("the container's record is gone".to_string()));
            }
        }
        provision::lock(&mut tx, &scope.role).await.map_err(failed)?;
        // Rule 2.
        if let Some(Key::Agent(id)) = container {
            if agents::by_id(&mut tx, id, false).await.map_err(failed)?.is_none() {
                return Err(Refusal::Failed("the container's record is gone".to_string()));
            }
        }
        // Rule 3.
        if container.is_none()
            && postgres_compartments::by_role(&mut tx, &scope.role, false).await.map_err(failed)?.is_none()
            && kind_of(&mut tx, compartment).await.map_err(failed)?.is_none()
        {
            return Err(Refusal::Absent("what the compartment would be of is not there".to_string()));
        }
        if postgres_compartments::is_dropping(&mut tx, &scope.role).await.map_err(failed)? {
            tx.rollback().await.map_err(|error| failed(error.into()))?;
            let dropped = finish_drop(conn, &scope.role, target).await;
            provision::unlock(conn, &scope.role).await.map_err(failed)?;
            dropped.map_err(failed)?;
            continue;
        }
        postgres_compartments::register(&mut tx, compartment, kind).await.map_err(failed)?;
        provision::role(&mut tx, &scope.role, &scope.password).await.map_err(failed)?;
        tx.commit().await.map_err(|error| failed(error.into()))?;
        provision::database(conn, &scope.role, target).await.map_err(failed)?;
        return Ok(());
    }
}

/// Remove the compartment, in the caller's transaction: its record
/// gone, its role put among those still to be dropped, its password
/// and its roles' forgotten. The drop of its database and its role is
/// [`drop_pending`]'s, once the caller has committed: `DROP DATABASE`
/// runs in no transaction. It takes the compartment's lock for the
/// transaction, so a making under way finishes before the record goes.
/// One that was never made, or is on no record, is put among those to
/// drop all the same, which drops what there is of it and nothing
/// else.
pub async fn remove(civilization: &Civilization, conn: &mut PgConnection, compartment: &Compartment) -> Result<(), store::Error> {
    let role = role_of(compartment);
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key(&role))
        .execute(&mut *conn)
        .await?;
    postgres_compartments::delete(conn, &role).await?;
    civilization.live.forget_scopes_of(&role).await;
    Ok(())
}

/// Drop every compartment still to be dropped: its database, what its
/// role owns, its role, each under its lock, and then it is no longer
/// to be. Run after each removal is committed, and at the civilization's
/// start for what a crash left. One that fails stays to be dropped,
/// and the next run tries it again; the first failure is answered
/// once every one has been tried.
pub async fn drop_pending(store: &Store, target: &Target) -> Result<(), store::Error> {
    let mut conn = store.acquire().await?;
    let mut first = None;
    for role in postgres_compartments::dropping(&mut conn).await? {
        let locked = provision::lock(&mut conn, &role).await;
        let dropped = match locked {
            Ok(()) => finish_drop(&mut conn, &role, target).await,
            Err(error) => Err(error),
        };
        // A connection that could not release the lock is closed,
        // which releases it, rather than given back to the pool
        // holding it, and the run ends there.
        if let Err(error) = provision::unlock(&mut conn, &role).await {
            conn.close_on_drop();
            return Err(error);
        }
        if let Err(error) = dropped {
            first.get_or_insert(error);
        }
    }
    first.map_or(Ok(()), Err)
}

/// One compartment's drop, under its lock: nothing where another drop
/// took it out already.
async fn finish_drop(conn: &mut PgConnection, role: &str, target: &Target) -> Result<(), store::Error> {
    if !postgres_compartments::is_dropping(conn, role).await? {
        return Ok(());
    }
    provision::drop(conn, role, target).await?;
    postgres_compartments::dropped(conn, role).await
}
