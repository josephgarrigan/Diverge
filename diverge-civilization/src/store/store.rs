//! The two pools, opened once, and the transactions begun on them.

use sqlx::pool::PoolConnection;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Connection as _, PgConnection, Postgres, Transaction};

use super::{Error, schema};

/// The database the civilization's own records are in, when the civilization
/// runs its own cluster. A remote URL names its database itself.
const DATABASE: &str = "diverge";

/// How many connections the records' pool holds at most.
const CONNECTIONS: u32 = 8;

/// How many connections the logs' pool holds at most.
const LOG_CONNECTIONS: u32 = 8;

/// The records and the logs, each reached through a pool of its own.
/// The rules:
///
/// 1. **A pool each.** Every item a container says is a statement, so
///    logs never take the connection a request waits for; and a request
///    that holds one of the records' connections may read a log without
///    waiting on itself.
/// 2. **A log's append does not wait for the disk.** The logs' pool
///    commits with `synchronous_commit` off. An append that was answered
///    outlives the civilization's death; the death of the database's own
///    host may take the last moments of them, always the latest and
///    never one from between.
#[derive(Debug, Clone)]
pub struct Store {
    /// The records' pool.
    pool: PgPool,
    /// The logs' pool.
    logs: PgPool,
}

/// Open the store at `url`, and apply the schema.
///
/// `local` is the civilization's own cluster, whose URL names no database:
/// `diverge` is made in it if absent — the civilization is its superuser —
/// and opened. A remote URL is opened exactly as given; the operator
/// names the database and it exists already. Then, in one
/// transaction, the schema is applied. The logs' pool opens its
/// connections as they are asked for.
pub async fn open(url: &str, local: bool) -> Result<Store, Error> {
    let options: PgConnectOptions = url.parse()?;
    let options = if local {
        create_database(options.clone()).await?;
        options.database(DATABASE)
    } else {
        options
    };
    let logs = PgPoolOptions::new()
        .max_connections(LOG_CONNECTIONS)
        // Rule 2 of `Store`.
        .after_connect(|conn, _| {
            Box::pin(async move {
                sqlx::query("SET synchronous_commit = off").execute(&mut *conn).await?;
                Ok(())
            })
        })
        .connect_lazy_with(options.clone());
    let pool = PgPoolOptions::new().max_connections(CONNECTIONS).connect_with(options).await?;
    let store = Store { pool, logs };
    let mut tx = store.begin().await?;
    schema::apply(&mut tx).await?;
    tx.commit().await?;
    Ok(store)
}

/// Make the civilization's database in a local cluster if it is absent, on a
/// connection to the cluster's own `postgres` database, since
/// `CREATE DATABASE` cannot run inside a transaction and the pool
/// has to be opened on the database it will use.
async fn create_database(options: PgConnectOptions) -> Result<(), Error> {
    let mut conn = PgConnection::connect_with(&options.database("postgres")).await?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_database WHERE datname = $1)")
        .bind(DATABASE)
        .fetch_one(&mut conn)
        .await?;
    if !exists {
        // The name is this crate's own constant, so it is quoted here
        // rather than bound: DDL takes no parameters.
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{DATABASE}\""))).execute(&mut conn).await?;
    }
    conn.close().await?;
    Ok(())
}

impl Store {
    /// Begin a transaction. Every request that writes runs inside
    /// one, and commits it only on the answer that says it was done;
    /// dropped, it is the rollback.
    pub async fn begin(&self) -> Result<Transaction<'static, Postgres>, Error> {
        Ok(self.pool.begin().await?)
    }

    /// Closes both pools, from this call on: what asks them for a
    /// connection is refused at once, where it would wait for a database
    /// that is no more. Nothing waits for the connections in use.
    pub fn close(&self) {
        drop(self.pool.close());
        drop(self.logs.close());
    }

    /// One connection, for a read that needs no transaction.
    pub async fn acquire(&self) -> Result<PoolConnection<Postgres>, Error> {
        Ok(self.pool.acquire().await?)
    }

    /// One of the logs' connections: what [`logs`](crate::logs) reads
    /// and appends on.
    pub async fn logs(&self) -> Result<PoolConnection<Postgres>, Error> {
        Ok(self.logs.acquire().await?)
    }
}
