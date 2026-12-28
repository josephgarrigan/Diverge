//! The DDL, applied at every start.

use sqlx::PgConnection;

use super::Error;

/// The schema, as `schema.sql` beside this file states it.
const SCHEMA: &str = include_str!("schema.sql");

/// Apply the schema on `conn`. Every statement is idempotent, so a
/// database that has the schema is left as it is.
/// The schema is made whole on a fresh database. A database an earlier
/// shape of it made is brought forward only where `schema.sql` says so,
/// beside the table it changes, in statements that do nothing once
/// done: a table that is there already is otherwise left as it was
/// made.
pub async fn apply(conn: &mut PgConnection) -> Result<(), Error> {
    sqlx::raw_sql(SCHEMA).execute(&mut *conn).await?;
    Ok(())
}
