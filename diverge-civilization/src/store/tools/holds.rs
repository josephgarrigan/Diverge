//! Which agents have which tools, and how.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, Row as _};

use crate::store::{AgentId, Error, ToolId};

/// One agent's having of one tool: declared by its last registration,
/// listed on its record, or both. A row is there while either holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hold {
    /// The tool.
    pub tool: ToolId,
    /// The agent.
    pub agent: AgentId,
    /// The order the agent first came to have the tool, among every
    /// hold there is: the order an agent is served its tools in.
    pub seq: i64,
    /// When the agent's registration last declared the tool's
    /// template; `None` where its program does not declare it.
    pub declared: Option<DateTime<Utc>>,
    /// Whether the agent's record lists the template.
    pub listed: bool,
}

/// The columns of a [`Hold`].
const SELECT: &str = "SELECT tool, agent, seq, declared, listed FROM diverge.tools_holds";

/// Every hold, in the order they came to be.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Hold>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} ORDER BY seq"))).fetch_all(&mut *conn).await?;
    rows.iter().map(hold).collect()
}

/// The agents that have the tool, in the order they came to.
pub async fn of_tool(conn: &mut PgConnection, tool: ToolId) -> Result<Vec<Hold>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE tool = $1 ORDER BY seq")))
        .bind(tool.0)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(hold).collect()
}

/// The tools the agent has, in the order it came to have them.
pub async fn of_agent(conn: &mut PgConnection, agent: AgentId) -> Result<Vec<Hold>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE agent = $1 ORDER BY seq")))
        .bind(agent.0)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(hold).collect()
}

/// The agent's hold of the tool, if it has it.
pub async fn of(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<Option<Hold>, Error> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE tool = $1 AND agent = $2")))
        .bind(tool.0)
        .bind(agent.0)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(hold).transpose()
}

/// Whether any agent has the tool.
pub async fn held(conn: &mut PgConnection, tool: ToolId) -> Result<bool, Error> {
    Ok(sqlx::query("SELECT 1 FROM diverge.tools_holds WHERE tool = $1 LIMIT 1")
        .bind(tool.0)
        .fetch_optional(&mut *conn)
        .await?
        .is_some())
}

/// The agent's registration declared the tool's template, now: a hold
/// it has already keeps its place, and whether it is listed.
pub async fn declare(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO diverge.tools_holds (tool, agent, declared) VALUES ($1, $2, now()) \
         ON CONFLICT (tool, agent) DO UPDATE SET declared = now()",
    )
    .bind(tool.0)
    .bind(agent.0)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The agent's registration declared the tools in `keep` and no
/// others: every other hold of the agent's is declared no more. The
/// rules:
///
/// 1. **A hold that is listed stays**, declared no more: the agent
///    has the tool still, by its record.
/// 2. **A hold that is not listed is removed**: the agent has the tool
///    no more. These are what is answered, by tool.
pub async fn undeclare_except(conn: &mut PgConnection, agent: AgentId, keep: &[ToolId]) -> Result<Vec<ToolId>, Error> {
    let kept: Vec<i64> = keep.iter().map(|tool| tool.0).collect();
    // Rule 1.
    sqlx::query("UPDATE diverge.tools_holds SET declared = NULL WHERE agent = $1 AND listed AND declared IS NOT NULL AND NOT (tool = ANY($2))")
        .bind(agent.0)
        .bind(&kept)
        .execute(&mut *conn)
        .await?;
    // Rule 2.
    let rows = sqlx::query("DELETE FROM diverge.tools_holds WHERE agent = $1 AND NOT listed AND NOT (tool = ANY($2)) RETURNING tool")
        .bind(agent.0)
        .bind(&kept)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(|row| Ok(ToolId(row.try_get("tool")?))).collect()
}

/// The agent's record lists the tool's template: a hold it has
/// already keeps its place, and whether it is declared.
pub async fn list(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO diverge.tools_holds (tool, agent, listed) VALUES ($1, $2, true) \
         ON CONFLICT (tool, agent) DO UPDATE SET listed = true",
    )
    .bind(tool.0)
    .bind(agent.0)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The agent's record lists the tool's template no more. Whether the
/// agent has the tool still: `true` where its program declares it,
/// and the hold stays, listed no more; `false` where the hold is
/// removed, or was never there.
pub async fn unlist(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<bool, Error> {
    let kept = sqlx::query("UPDATE diverge.tools_holds SET listed = false WHERE tool = $1 AND agent = $2 AND declared IS NOT NULL")
        .bind(tool.0)
        .bind(agent.0)
        .execute(&mut *conn)
        .await?
        .rows_affected()
        > 0;
    if !kept {
        sqlx::query("DELETE FROM diverge.tools_holds WHERE tool = $1 AND agent = $2")
            .bind(tool.0)
            .bind(agent.0)
            .execute(&mut *conn)
            .await?;
    }
    Ok(kept)
}

/// The agent has no tool any more: every hold of its removed. What
/// its delete does before the tools nothing has are looked for.
pub async fn release_agent(conn: &mut PgConnection, agent: AgentId) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.tools_holds WHERE agent = $1").bind(agent.0).execute(&mut *conn).await?;
    Ok(())
}

/// One row of [`SELECT`].
fn hold(row: &sqlx::postgres::PgRow) -> Result<Hold, Error> {
    Ok(Hold {
        tool: ToolId(row.try_get("tool")?),
        agent: AgentId(row.try_get("agent")?),
        seq: row.try_get("seq")?,
        declared: row.try_get("declared")?,
        listed: row.try_get("listed")?,
    })
}
