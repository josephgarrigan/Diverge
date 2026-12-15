//! Removing tools, and the lock every making and removing takes.

use sqlx::PgConnection;

use super::{Tool, of_owner_agent};
use crate::store::{AgentId, Error, ToolId};

/// The lock on a tool template's tools, held to the transaction's
/// end: taken by everything that makes a tool of the template or
/// removes one, and by what makes or removes the template and its
/// compartment, so that none of them sees a tool the other is taking
/// away. The rules:
///
/// 1. **By the template's id alone.** It is an advisory lock on the
///    id, so it is there whether or not this daemon has the template:
///    another daemon's tool is made from a template this one may have
///    no row of, and is locked the same way.
/// 2. **In one order.** Whoever takes it for several templates takes
///    them sorted by id, so that two of them never wait on each other.
/// 3. **Before the rows.** It is taken before any tool's row is read
///    to be changed, and before an agent's.
pub async fn lock(conn: &mut PgConnection, template: &str) -> Result<(), Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('diverge.tools:' || $1, 0))")
        .bind(template)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// [`lock`] for every one of `templates`, in rule 2's order.
pub async fn lock_all(conn: &mut PgConnection, templates: &[String]) -> Result<(), Error> {
    let mut sorted: Vec<&String> = templates.iter().collect();
    sorted.sort();
    sorted.dedup();
    for template in sorted {
        lock(conn, template).await?;
    }
    Ok(())
}

/// Remove one tool's row, its holds and its edges with it. That
/// nothing has it is the caller's to have found under the template's
/// [`lock`].
pub async fn delete(conn: &mut PgConnection, id: ToolId) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.tools WHERE id = $1").bind(id.0).execute(&mut *conn).await?;
    Ok(())
}

/// Remove every tool the agent owns, and answer them: what its delete
/// takes, whatever is connected to them.
pub async fn delete_of_owner_agent(conn: &mut PgConnection, agent: AgentId) -> Result<Vec<Tool>, Error> {
    let removed = of_owner_agent(conn, agent).await?;
    sqlx::query("DELETE FROM diverge.tools WHERE owner_agent = $1")
        .bind(agent.0)
        .execute(&mut *conn)
        .await?;
    Ok(removed)
}
