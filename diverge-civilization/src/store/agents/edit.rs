//! Changing what an edit may change about an agent's row: its name.

use sqlx::PgConnection;

use crate::store::{AgentId, Error};

/// What a rename came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Updated {
    /// The name is as given.
    Updated,
    /// The name is another agent's already; nothing changed.
    InUse,
}

/// Name the agent `name`, or leave it with none.
pub async fn rename(conn: &mut PgConnection, id: AgentId, name: Option<&str>) -> Result<Updated, Error> {
    let written = sqlx::query("UPDATE diverge.agents SET name = $2 WHERE id = $1").bind(id.0).bind(name).execute(&mut *conn).await;
    match written {
        Ok(_) => Ok(Updated::Updated),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => Ok(Updated::InUse),
        Err(error) => Err(error.into()),
    }
}
