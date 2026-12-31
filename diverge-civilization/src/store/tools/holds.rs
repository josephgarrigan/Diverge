//! Which agents have which tools.

use sqlx::{PgConnection, Row as _};

use crate::store::{AgentId, Error, ToolId};

/// One agent's having of one tool: by its template, which lists the
/// tool's, or attached to it. Which of the two is its template's to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hold {
    /// The tool.
    pub tool: ToolId,
    /// The agent.
    pub agent: AgentId,
    /// The order the agent came to have the tool, among every
    /// hold there is: the order an agent is served its tools in.
    pub seq: i64,
}

/// The columns of a [`Hold`].
const SELECT: &str = "SELECT tool, agent, seq FROM diverge.tools_holds";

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

/// Whether any agent has the tool.
pub async fn held(conn: &mut PgConnection, tool: ToolId) -> Result<bool, Error> {
    Ok(sqlx::query("SELECT 1 FROM diverge.tools_holds WHERE tool = $1 LIMIT 1")
        .bind(tool.0)
        .fetch_optional(&mut *conn)
        .await?
        .is_some())
}

/// The agent has the tool from now, after every one it has already. One
/// it has keeps its place.
pub async fn add(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<(), Error> {
    sqlx::query("INSERT INTO diverge.tools_holds (tool, agent) VALUES ($1, $2) ON CONFLICT (tool, agent) DO NOTHING")
        .bind(tool.0)
        .bind(agent.0)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The agent has the tool no more, where it had it. That it was attached,
/// and not its template's, is the caller's to have checked.
pub async fn remove(conn: &mut PgConnection, tool: ToolId, agent: AgentId) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.tools_holds WHERE tool = $1 AND agent = $2")
        .bind(tool.0)
        .bind(agent.0)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The agent has no tool any more: every hold of its removed. What
/// its delete does, whoever's the tools are.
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
    })
}
