//! The identities the database keeps.

use std::collections::HashMap;
use std::sync::Arc;

use diverge_sdk::identities::{Credential, Error, Key, Name, Record, Storage, Turn};
use diverge_sdk::shared::Identity;
use futures_util::future::BoxFuture;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row as _};
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::store::{self, Store};

/// The identities the civilization's database keeps, as the SDK reads and
/// writes them. The rules:
///
/// 1. **A row whole.** An identity is one row, its key among its columns,
///    so every read is an identity whole and a good token is read with no
///    turn taken.
/// 2. **Turns are the process's.** One civilization runs on a database, so
///    what keeps two refreshes of an identity apart is a lock in here and
///    not one in the database.
/// 3. **Written before the turn ends**, on the records' pool, whose commit
///    waits for the disk: a refresh token that was replaced is spent, and
///    the new one is never lost to a crash.
/// 4. **A login keeps no refresh waiting.** A person takes minutes to
///    approve one. It has a lock of its own, which keeps a second login of
///    the identity out, and takes the identity's turn only to write.
#[derive(Debug)]
pub struct Kept {
    store: Store,
    turns: Locks,
    logins: Locks,
}

impl Kept {
    /// The identities `store` keeps.
    pub fn new(store: Store) -> Kept {
        Kept { store, turns: Locks::default(), logins: Locks::default() }
    }

    /// `name`'s turn, for a delete that is one transaction with what it
    /// was judged by: no refresh puts the identity back while it is held.
    /// Taken before any connection is, since whoever has it needs one.
    pub async fn hold(&self, name: &Name) -> OwnedMutexGuard<()> {
        self.turns.wait(name).await
    }
}

/// A lock for each identity that has one held or waited for, and none for
/// any other.
#[derive(Debug, Default)]
struct Locks(Mutex<HashMap<Name, Arc<Mutex<()>>>>);

impl Locks {
    /// `name`'s lock, and every one nobody has any use for let go.
    async fn of(&self, name: &Name) -> Arc<Mutex<()>> {
        let mut locks = self.0.lock().await;
        locks.retain(|_, lock| Arc::strong_count(lock) > 1);
        Arc::clone(locks.entry(name.clone()).or_default())
    }

    /// `name`'s lock, held, once nobody else holds it.
    async fn wait(&self, name: &Name) -> OwnedMutexGuard<()> {
        self.of(name).await.lock_owned().await
    }

    /// `name`'s lock, held, or `None` at once while another holds it.
    async fn attempt(&self, name: &Name) -> Option<OwnedMutexGuard<()>> {
        self.of(name).await.try_lock_owned().ok()
    }
}

impl Storage for Kept {
    fn reads_whole(&self) -> bool {
        true
    }

    fn turn<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Turn>, Error>> {
        Box::pin(async move { Ok(Some(Box::new(self.turns.wait(name).await) as Turn)) })
    }

    fn login<'a>(&'a self, name: &'a Name, wait: bool) -> BoxFuture<'a, Result<Option<Turn>, Error>> {
        Box::pin(async move {
            let held = if wait { Some(self.logins.wait(name).await) } else { self.logins.attempt(name).await };
            Ok(held.map(|held| Box::new(held) as Turn))
        })
    }

    fn read<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Credential>, Error>> {
        Box::pin(async move {
            let mut conn = self.store.acquire().await.map_err(failed)?;
            by_name(&mut conn, name).await.map_err(failed)
        })
    }

    fn key<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Key>, Error>> {
        Box::pin(async move { Ok(self.read(name).await?.and_then(|held| held.key)) })
    }

    fn refreshed<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(async move {
            let mut conn = self.store.acquire().await.map_err(failed)?;
            put(&mut conn, record, key).await.map_err(failed)
        })
    }

    fn signed_in<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(async move {
            // Rule 4: the turn, for the write alone.
            let _turn = self.turns.wait(&record.name()).await;
            let mut conn = self.store.acquire().await.map_err(failed)?;
            put(&mut conn, record, key).await.map_err(failed)
        })
    }

    fn remove<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<bool, Error>> {
        Box::pin(async move {
            // A refresh under way would put the identity back.
            let _turn = self.turns.wait(name).await;
            let mut tx = self.store.begin().await.map_err(failed)?;
            let there = delete(&mut tx, name, true).await.map_err(failed)?;
            tx.commit().await.map_err(|error| failed(error.into()))?;
            Ok(there)
        })
    }

    fn list(&self) -> BoxFuture<'_, Result<Vec<Name>, Error>> {
        Box::pin(async move {
            let mut conn = self.store.acquire().await.map_err(failed)?;
            names(&mut conn).await.map_err(failed)
        })
    }
}

/// A failure of the database's, as the SDK carries a storage's.
fn failed(error: store::Error) -> Error {
    Error::Storage(Box::new(error))
}

/// Every identity's name, by issuer and then subject: what a request that
/// has a connection already lists them on, needing no second one.
pub async fn names(conn: &mut PgConnection) -> Result<Vec<Name>, store::Error> {
    let rows = sqlx::query("SELECT issuer, subject FROM diverge.identities").fetch_all(&mut *conn).await?;
    let mut names = Vec::with_capacity(rows.len());
    for row in &rows {
        names.push(Name { issuer: row.try_get("issuer")?, subject: row.try_get("subject")? });
    }
    // By their bytes, whatever the database's collation.
    names.sort();
    Ok(names)
}

/// The identity `name`, whole.
async fn by_name(conn: &mut PgConnection, name: &Name) -> Result<Option<Credential>, store::Error> {
    let row = sqlx::query(
        "SELECT issuer, subject, client_id, token_endpoint, scope, resource, refresh_token, \
         access_token, access_expires, id_token, id_expires, key \
         FROM diverge.identities WHERE issuer = $1 AND subject = $2",
    )
    .bind(&name.issuer)
    .bind(&name.subject)
    .fetch_optional(&mut *conn)
    .await?;
    row.as_ref().map(credential).transpose()
}

/// A row, as the identity it is.
fn credential(row: &PgRow) -> Result<Credential, store::Error> {
    let seed: &[u8] = row.try_get("key")?;
    let seed: [u8; 32] = seed.try_into().map_err(|_| sqlx::Error::ColumnDecode {
        index: "key".to_string(),
        source: "an identity's key is not a 32-byte seed".into(),
    })?;
    Ok(Credential {
        record: Record {
            issuer: row.try_get("issuer")?,
            subject: row.try_get("subject")?,
            client_id: row.try_get("client_id")?,
            token_endpoint: row.try_get("token_endpoint")?,
            scope: row.try_get("scope")?,
            resource: row.try_get("resource")?,
            refresh_token: row.try_get("refresh_token")?,
            access_token: row.try_get("access_token")?,
            access_expires: row.try_get("access_expires")?,
            id_token: row.try_get("id_token")?,
            id_expires: row.try_get("id_expires")?,
        },
        key: Some(Key::from_seed(seed.into())),
    })
}

/// `record` and `key` made the identity's row, replacing the one there.
async fn put(conn: &mut PgConnection, record: &Record, key: &Key) -> Result<(), store::Error> {
    sqlx::query(
        "INSERT INTO diverge.identities (issuer, subject, client_id, token_endpoint, scope, resource, \
         refresh_token, access_token, access_expires, id_token, id_expires, key) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         ON CONFLICT (issuer, subject) DO UPDATE SET client_id = EXCLUDED.client_id, \
         token_endpoint = EXCLUDED.token_endpoint, scope = EXCLUDED.scope, resource = EXCLUDED.resource, \
         refresh_token = EXCLUDED.refresh_token, access_token = EXCLUDED.access_token, \
         access_expires = EXCLUDED.access_expires, id_token = EXCLUDED.id_token, \
         id_expires = EXCLUDED.id_expires, key = EXCLUDED.key",
    )
    .bind(&record.issuer)
    .bind(&record.subject)
    .bind(&record.client_id)
    .bind(&record.token_endpoint)
    .bind(&record.scope)
    .bind(&record.resource)
    .bind(&record.refresh_token)
    .bind(&record.access_token)
    .bind(record.access_expires)
    .bind(&record.id_token)
    .bind(record.id_expires)
    .bind(&key.seed()[..])
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Have every other request that locks the identity wait for this
/// transaction's end: one with no row yet, of its own or of its tags, as
/// one with either; and each row there is, for whoever writes it with no
/// such lock.
pub async fn lock(conn: &mut PgConnection, identity: &Identity) -> Result<(), store::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended(jsonb_build_array('identity', $1::text, $2::text)::text, 0))")
        .bind(&identity.issuer)
        .bind(&identity.subject)
        .execute(&mut *conn)
        .await?;
    for query in [
        "SELECT 1 FROM diverge.identities WHERE issuer = $1 AND subject = $2 FOR UPDATE",
        "SELECT 1 FROM diverge.identity_tags WHERE issuer = $1 AND subject = $2 FOR UPDATE",
    ] {
        sqlx::query(query).bind(&identity.issuer).bind(&identity.subject).execute(&mut *conn).await?;
    }
    Ok(())
}

/// The identity's row gone, and its tags' with it where `tags`: whether the
/// identity had a row. The caller holds its turn, and the transaction.
pub async fn delete(conn: &mut PgConnection, name: &Name, tags: bool) -> Result<bool, store::Error> {
    if tags {
        let identity = Identity { issuer: name.issuer.clone(), subject: name.subject.clone() };
        super::set_tags(conn, &identity, &[]).await?;
    }
    let done = sqlx::query("DELETE FROM diverge.identities WHERE issuer = $1 AND subject = $2")
        .bind(&name.issuer)
        .bind(&name.subject)
        .execute(&mut *conn)
        .await?;
    Ok(done.rows_affected() > 0)
}
