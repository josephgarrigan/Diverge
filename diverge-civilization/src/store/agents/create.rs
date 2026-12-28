//! Making an agent.

use diverge_sdk::civilization::creator::Creator;
use sqlx::types::Json;
use sqlx::{PgConnection, Row as _};

use crate::store::{AgentId, Error, counters};

/// What a new agent is made of: the create's members, checked by the
/// caller — the template live.
#[derive(Debug, Clone)]
pub struct New {
    /// The template, by id.
    pub template: String,
    /// The name, if any.
    pub name: Option<String>,
    /// Who makes it.
    pub creator: Creator,
}

/// What a create came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Created {
    /// The agent, made, with the index it was given.
    Created(AgentId, u64),
    /// The name is another agent's already; nothing was made.
    Exists,
}

/// Insert the agent, its index the next for its template, holding no
/// tag yet. The counter is advanced in the caller's transaction, so
/// a create that is not committed gives the number back.
pub async fn create(conn: &mut PgConnection, new: &New) -> Result<Created, Error> {
    let index = counters::next(conn, &format!("agents:{}", new.template)).await?;
    let inserted = sqlx::query(
        "INSERT INTO diverge.agents (template, index, name, creator) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&new.template)
    .bind(i64::try_from(index).unwrap_or(i64::MAX))
    .bind(&new.name)
    .bind(Json(&new.creator))
    .fetch_one(&mut *conn)
    .await;
    match inserted {
        Ok(row) => Ok(Created::Created(AgentId(row.try_get("id")?), index)),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => Ok(Created::Exists),
        Err(error) => Err(error.into()),
    }
}
