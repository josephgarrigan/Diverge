//! Loading tools.

use diverge_sdk::daemon::reference;
use diverge_sdk::shared::containers::info::Scope;
use sqlx::PgConnection;

use super::row::{self, ORDER, SELECT};
use super::{Tool, Where, scope_name};
use crate::store::{AgentId, ToolId, Error, agents};

/// Every tool, oldest first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Tool>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} {ORDER}"))).fetch_all(&mut *conn).await?;
    rows.iter().map(row::tool).collect()
}

/// The tool with the id, if any. With `lock`, its row is locked for
/// the transaction.
pub async fn by_id(conn: &mut PgConnection, id: ToolId, lock: bool) -> Result<Option<Tool>, Error> {
    let locking = if lock { " FOR UPDATE OF t" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE t.id = $1{locking}")))
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(row::tool).transpose()
}

/// The tool under the scope key, if any: the template, the scope, and
/// the owner the scope names — the agent, or nobody. With `lock`, its
/// row is locked for the transaction.
pub async fn by_scope(
    conn: &mut PgConnection,
    template: &str,
    scope: Scope,
    owner_agent: Option<AgentId>,
    lock: bool,
) -> Result<Option<Tool>, Error> {
    let locking = if lock { " FOR UPDATE OF t" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE t.template = $1 AND t.scope = $2 AND t.owner_agent IS NOT DISTINCT FROM $3{locking}"
    )))
    .bind(template)
    .bind(scope_name(scope))
    .bind(owner_agent.map(|agent| agent.0))
    .fetch_optional(&mut *conn)
    .await?;
    row.as_ref().map(row::tool).transpose()
}

/// The tool the reference names, if any: its template under its
/// owner — an agent, named either way and found or not, or nobody.
/// With `lock`, its row is locked for the transaction.
pub async fn by_reference(conn: &mut PgConnection, reference: &reference::Tool, lock: bool) -> Result<Option<Tool>, Error> {
    let template = reference.template.as_str();
    match &reference.owner {
        reference::Owner::Agent(agent) => {
            let Some(agent) = agents::by_reference(conn, agent, false).await? else {
                return Ok(None);
            };
            by_scope(conn, template, Scope::Instance, Some(agent.id), lock).await
        }
        reference::Owner::Template => by_scope(conn, template, Scope::Template, None, lock).await,
        // Another daemon's: no tool of this one's.
        reference::Owner::Daemon(_) => Ok(None),
    }
}

/// What the row with the id is — a tool of this daemon, or another
/// daemon's — read before it is read whole; `None` for no row.
pub async fn where_is(conn: &mut PgConnection, id: ToolId) -> Result<Option<Where>, Error> {
    let scope: Option<String> = sqlx::query_scalar("SELECT scope FROM diverge.tools WHERE id = $1")
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(scope.map(|scope| if scope == "remote" { Where::Remote } else { Where::Here }))
}

/// Every tool of the template, under every owner. With `lock`, each
/// row is locked for the transaction.
pub async fn of_template(conn: &mut PgConnection, template: &str, lock: bool) -> Result<Vec<Tool>, Error> {
    let locking = if lock { " FOR UPDATE OF t" } else { "" };
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE t.template = $1 {ORDER}{locking}")))
        .bind(template)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(row::tool).collect()
}

/// Every tool owned by the agent: the instance ones of its own.
pub async fn of_owner_agent(conn: &mut PgConnection, agent: AgentId) -> Result<Vec<Tool>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE t.owner_agent = $1 {ORDER}")))
        .bind(agent.0)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(row::tool).collect()
}

/// Every tool the agent is attached to, in the tools' order.
pub async fn of_agent(conn: &mut PgConnection, agent: AgentId) -> Result<Vec<Tool>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE t.id IN (SELECT tool FROM diverge.tools_holds WHERE agent = $1) {ORDER}"
    )))
    .bind(agent.0)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(row::tool).collect()
}

/// The template of every tool no agent has, each once: what a reaping
/// at the daemon's start looks at.
pub async fn unheld_templates(conn: &mut PgConnection) -> Result<Vec<String>, Error> {
    Ok(sqlx::query_scalar("SELECT DISTINCT t.template FROM diverge.tools t WHERE NOT EXISTS (SELECT 1 FROM diverge.tools_holds h WHERE h.tool = t.id)")
        .fetch_all(&mut *conn)
        .await?)
}

/// The template of every tool the agent has or owns, each once, this
/// daemon's and another daemon's alike: what its delete locks before
/// it removes anything.
pub async fn templates_of_agent(conn: &mut PgConnection, agent: AgentId) -> Result<Vec<String>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT t.template FROM diverge.tools t JOIN diverge.tools_holds h ON h.tool = t.id WHERE h.agent = $1          UNION SELECT template FROM diverge.tools WHERE owner_agent = $1",
    )
    .bind(agent.0)
    .fetch_all(&mut *conn)
    .await?)
}

/// The tool of the template the agent's record lists, this daemon's
/// or another daemon's; `None` where it lists none.
pub async fn listed(conn: &mut PgConnection, agent: AgentId, template: &str) -> Result<Option<ToolId>, Error> {
    let id: Option<i64> = sqlx::query_scalar(
        "SELECT t.id FROM diverge.tools t JOIN diverge.tools_holds h ON h.tool = t.id WHERE h.agent = $1 AND h.listed AND t.template = $2",
    )
    .bind(agent.0)
    .bind(template)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id.map(ToolId))
}
