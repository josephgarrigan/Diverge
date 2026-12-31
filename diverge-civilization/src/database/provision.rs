//! The statements a compartment is: made, and dropped.
//!
//! Run on the civilization's own connection, as the URL's role, which holds
//! `CREATEROLE` and `CREATEDB`, on Postgres 16 or newer, and nothing
//! more. The role name is structurally `[a-z0-9_]`, so it is written
//! bare, as the role's name and as its database's; the verifier is a
//! quoted literal.
//!
//! Every statement states what is to be, whatever was there: a role of
//! the name, found in any state, is put in the civilization's. There is no
//! other path for a role an earlier civilization made.
//!
//! The making and the drop of one compartment are serialized by a
//! session advisory lock on its role, [`lock`] and [`unlock`], since a
//! database is made and dropped outside any transaction and a
//! transaction's lock would not cover it.

use std::str::FromStr as _;

use postgres_protocol::escape::escape_literal;
use postgres_protocol::password::scram_sha_256;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection as _, PgConnection, Row as _};

use super::{Target, lock_key};
use crate::store::{self, postgres_compartments};

/// The oldest Postgres the civilization provisions on: 16, whose
/// `CREATEROLE` gives the role that makes another `ADMIN` over it and
/// over no role it did not make, and whose databases' `public` belongs
/// to their owner.
const MINIMUM_SERVER_VERSION: i32 = 160000;

/// Whether the civilization may provision a compartment here: Postgres 16 or
/// newer, and its role a superuser or holding both `CREATEROLE` and
/// `CREATEDB`. The lack, in a sentence, when it may not.
pub async fn capable(conn: &mut PgConnection) -> Result<Result<(), String>, store::Error> {
    let row = sqlx::query(
        "SELECT current_setting('server_version_num')::int AS version, \
         rolsuper OR rolcreaterole AS roles, rolsuper OR rolcreatedb AS databases \
         FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(Err("the civilization's role is not in pg_roles".to_string()));
    };
    let version: i32 = row.try_get("version")?;
    let roles: bool = row.try_get("roles")?;
    let databases: bool = row.try_get("databases")?;
    Ok(if version < MINIMUM_SERVER_VERSION {
        Err(format!("the database is Postgres {}, and a container's compartment needs Postgres 16 or newer", version / 10000))
    } else if !roles {
        Err("the civilization's role holds no CREATEROLE, so it cannot make a container's role".to_string())
    } else if !databases {
        Err("the civilization's role holds no CREATEDB, so it cannot make a container's database".to_string())
    } else {
        Ok(())
    })
}

/// Take the compartment's lock, for the session: held until [`unlock`],
/// through a transaction's commit and beyond it. Taken inside a
/// transaction, it is taken after every lock that transaction took
/// before it, which is the order every caller keeps.
pub async fn lock(conn: &mut PgConnection, role: &str) -> Result<(), store::Error> {
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(lock_key(role))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Release the compartment's lock. One not held is released as
/// nothing.
pub async fn unlock(conn: &mut PgConnection, role: &str) -> Result<(), store::Error> {
    sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(lock_key(role))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Make the role, or find it made and put it in the civilization's state: a
/// login, a member of nothing, able to make no role and no database,
/// given the SCRAM-SHA-256 verifier of `password`, with no setting of
/// its own; and the civilization's role a member of it, with `SET`, which
/// makes a database it owns, and `INHERIT`, which drops that database,
/// what the role owns and its sessions. Inside the caller's
/// transaction, under [`lock`].
///
/// Superuser, replication and bypassing row security are stated at the
/// making and not again: only a superuser may state them of a role
/// that is there.
pub async fn role(conn: &mut PgConnection, role: &str, password: &str) -> Result<(), store::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DO $$ BEGIN CREATE ROLE {role} LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOREPLICATION NOBYPASSRLS; \
         EXCEPTION WHEN duplicate_object THEN NULL; END $$"
    )))
    .execute(&mut *conn)
    .await?;
    let verifier = escape_literal(&scram_sha_256(password.as_bytes()));
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "ALTER ROLE {role} LOGIN NOCREATEDB NOCREATEROLE NOINHERIT PASSWORD {verifier}"
    )))
    .execute(&mut *conn)
    .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("ALTER ROLE {role} RESET ALL")))
        .execute(&mut *conn)
        .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("GRANT {role} TO CURRENT_USER WITH INHERIT TRUE, SET TRUE")))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Make the compartment's role a member's: the civilization's role a
/// member of `member`, with `INHERIT` and `SET`, as of the owner; the
/// owner a member of it the same way, so that whatever the role ever
/// makes is the owner's to change; and the right to connect to the
/// owner's database, which is the one right a role is made with —
/// every other is the owner's to grant. The role itself as [`role`]
/// makes one. Inside the caller's transaction, under
/// [`lock_for_transaction`] of the member and
/// [`lock_shared_for_transaction`] of the owner.
pub async fn member(conn: &mut PgConnection, owner: &str, member: &str, password: &str) -> Result<(), store::Error> {
    role(conn, member, password).await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("GRANT {member} TO {owner} WITH INHERIT TRUE, SET TRUE")))
        .execute(&mut *conn)
        .await?;
    // One at a time over a database, and the last lock taken: its rights
    // are one row, which Postgres refuses to have two transactions write.
    lock_for_transaction(conn, &format!("{owner} connect")).await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("GRANT CONNECT ON DATABASE {owner} TO {member}")))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Take a role's lock for the caller's transaction, alone.
pub async fn lock_for_transaction(conn: &mut PgConnection, role: &str) -> Result<(), store::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key(role))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Take a compartment's lock for the caller's transaction, shared: held
/// beside every other making of the compartment's roles, and never
/// beside its making or its drop, which hold it alone.
pub async fn lock_shared_for_transaction(conn: &mut PgConnection, role: &str) -> Result<(), store::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared($1)")
        .bind(lock_key(role))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Make the role's database, or find it made: of the role's name,
/// owned by the role, copied from `template0` so that nothing anyone
/// put in `template1` is in it, and connected to by its owner and the
/// roles it is granted to alone. The owner owns its `public`, where an
/// unqualified name lands, and may make schemas of its own and the
/// extensions Postgres trusts; `PUBLIC` holds nothing on the database
/// or on `public`, so a role of the compartment holds no right the
/// owner did not grant it. Outside any transaction, which
/// `CREATE DATABASE` cannot run in, after [`role`] is committed, under
/// [`lock`]. The rules:
///
/// 1. **A database made whole is the owner's as the owner left it**:
///    on record as made and there, nothing is done to it.
/// 2. **Otherwise it is made, or its making finished**, every step
///    whatever the one before left: made taking no connection; its
///    `PUBLIC` given nothing; opened; `PUBLIC` given nothing on its
///    `public`, from inside it; then put on record as made. No
///    statement is undone by a crash after it, so a crash at any step
///    leaves a database that is either closed to everyone or open to
///    the owner and the civilization alone — no role of the compartment is
///    made before its making is done — and the next making finishes
///    it.
pub async fn database(conn: &mut PgConnection, role: &str, target: &Target) -> Result<(), store::Error> {
    let there = sqlx::query("SELECT 1 FROM pg_database WHERE datname = $1")
        .bind(role)
        .fetch_optional(&mut *conn)
        .await?
        .is_some();
    // Rule 1.
    if there && postgres_compartments::is_made(conn, role).await? {
        return Ok(());
    }
    // Rule 2.
    if !there {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "CREATE DATABASE {role} OWNER {role} TEMPLATE template0 ALLOW_CONNECTIONS false"
        )))
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(sqlx::AssertSqlSafe(format!("REVOKE ALL ON DATABASE {role} FROM PUBLIC")))
        .execute(&mut *conn)
        .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("ALTER DATABASE {role} ALLOW_CONNECTIONS true")))
        .execute(&mut *conn)
        .await?;
    let mut inside = inside(target, role).await?;
    let revoked = sqlx::query(
        "DO $$ BEGIN IF EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = 'public') THEN \
         REVOKE ALL ON SCHEMA public FROM PUBLIC; END IF; END $$",
    )
    .execute(&mut inside)
    .await;
    let _ = inside.close().await;
    revoked?;
    postgres_compartments::made(conn, role).await
}

/// A connection of the civilization's role into another database of the
/// server: the target's, with the database named `database`. The
/// civilization's role reaches a compartment's database as a member of its
/// owner.
async fn inside(target: &Target, database: &str) -> Result<PgConnection, store::Error> {
    let options = PgConnectOptions::from_str(&target.url)?.database(database);
    Ok(PgConnection::connect_with(&options).await?)
}

/// Drop the compartment: its database, with every session of it ended
/// and everything in it; then each of its roles, and its own role last.
/// Each is dropped if it is there, so a drop that stopped partway is
/// finished by the next. Outside any transaction, which
/// `DROP DATABASE` cannot run in, under [`lock`]. For each role:
///
/// 1. **The civilization's role is made a member of it**, with `INHERIT`, as
///    a making makes it: what a role holds and owns is the civilization's to
///    drop only so.
/// 2. **What it holds in every other database is dropped there**, from
///    inside each: another compartment's owner may have granted it
///    something, and a role that holds anything anywhere cannot be
///    dropped.
/// 3. **What it holds in the civilization's database, and on the server, is
///    dropped.**
/// 4. **The role is dropped.**
pub async fn drop(conn: &mut PgConnection, role: &str, target: &Target) -> Result<(), store::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS {role} WITH (FORCE)")))
        .execute(&mut *conn)
        .await?;
    let rows = sqlx::query(
        "SELECT rolname FROM pg_roles WHERE starts_with(rolname, $1) OR rolname = $2 \
         ORDER BY rolname = $2, rolname",
    )
    .bind(format!("{role}_"))
    .bind(role)
    .fetch_all(&mut *conn)
    .await?;
    for row in rows {
        let name: String = row.try_get("rolname")?;
        // Rule 1.
        sqlx::query(sqlx::AssertSqlSafe(format!("GRANT {name} TO CURRENT_USER WITH INHERIT TRUE, SET TRUE")))
            .execute(&mut *conn)
            .await?;
        // Rule 2.
        let databases = sqlx::query(
            "SELECT DISTINCT d.datname FROM pg_shdepend s JOIN pg_database d ON d.oid = s.dbid \
             WHERE s.refclassid = 'pg_authid'::regclass \
             AND s.refobjid = (SELECT oid FROM pg_roles WHERE rolname = $1) \
             AND d.datname <> current_database()",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        for database in databases {
            let database: String = database.try_get("datname")?;
            let mut inside = inside(target, &database).await?;
            let dropped = sqlx::query(sqlx::AssertSqlSafe(format!("DROP OWNED BY {name}")))
                .execute(&mut inside)
                .await;
            let _ = inside.close().await;
            dropped?;
        }
        // Rules 3 and 4.
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP OWNED BY {name}")))
            .execute(&mut *conn)
            .await?;
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP ROLE IF EXISTS {name}")))
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}
