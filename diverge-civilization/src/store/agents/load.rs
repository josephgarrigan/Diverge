//! Loading agents.

use diverge_sdk::civilization::reference;
use sqlx::{PgConnection, Row as _};

use super::Agent;
use super::row::{self, ORDER, SELECT};
use crate::store::{AgentId, Error};

/// Every agent, oldest first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Agent>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} {ORDER}"))).fetch_all(&mut *conn).await?;
    rows.iter().map(row::agent).collect()
}

/// The agent with the id, if any. With `lock`, its row is locked for
/// the transaction.
pub async fn by_id(conn: &mut PgConnection, id: AgentId, lock: bool) -> Result<Option<Agent>, Error> {
    let locking = if lock { " FOR UPDATE" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE id = $1{locking}")))
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(row::agent).transpose()
}

/// The agent the reference names, if any — by name, or by template
/// and index. With `lock`, its row is locked for the transaction, so
/// that two changes of one agent take turns.
pub async fn by_reference(conn: &mut PgConnection, reference: &reference::Agent, lock: bool) -> Result<Option<Agent>, Error> {
    let found = match reference {
        reference::Agent::Name { name } => {
            sqlx::query("SELECT id FROM diverge.agents WHERE name = $1")
                .bind(name)
                .fetch_optional(&mut *conn)
                .await?
        }
        reference::Agent::TemplateIndex { template, index } => {
            sqlx::query("SELECT id FROM diverge.agents WHERE template = $1 AND index = $2")
                .bind(template)
                .bind(i64::try_from(*index).unwrap_or(i64::MAX))
                .fetch_optional(&mut *conn)
                .await?
        }
    };
    let Some(found) = found else {
        return Ok(None);
    };
    by_id(conn, AgentId(found.try_get("id")?), lock).await
}

/// The templates the agents were made from, by id, each once, in no
/// order. An agent that no longer exists adds none.
pub async fn templates_of(conn: &mut PgConnection, agents: &[AgentId]) -> Result<Vec<String>, Error> {
    let ids: Vec<i64> = agents.iter().map(|agent| agent.0).collect();
    let rows = sqlx::query("SELECT DISTINCT template FROM diverge.agents WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.iter().map(|row| row.get("template")).collect())
}
