//! Which accounts and templates name which tools their authorizer.

use diverge_sdk::civilization::authorizer::Named;
use diverge_sdk::shared::Identity;
use sqlx::{PgConnection, Row as _};

use crate::store::{AccountId, Error, ToolId};

/// What names an authorizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Namer<'a> {
    /// An account.
    Account(AccountId),
    /// An agent template, by id.
    AgentTemplate(&'a str),
    /// A tool template, by id.
    ToolTemplate(&'a str),
}

/// The tool the namer names; `None` where it names none, its authorizer
/// being `Admin` or `None`.
pub async fn by(conn: &mut PgConnection, namer: Namer<'_>) -> Result<Option<ToolId>, Error> {
    let query = match namer {
        Namer::Account(id) => sqlx::query_scalar("SELECT tool FROM diverge.tools_named WHERE account = $1").bind(id.0),
        Namer::AgentTemplate(id) => sqlx::query_scalar("SELECT tool FROM diverge.tools_named WHERE agents_template = $1").bind(id),
        Namer::ToolTemplate(id) => sqlx::query_scalar("SELECT tool FROM diverge.tools_named WHERE tools_template = $1").bind(id),
    };
    let tool: Option<i64> = query.fetch_optional(&mut *conn).await?;
    Ok(tool.map(ToolId))
}

/// The namer names `tool`, and nothing it named before; `None` is no
/// tool. The tools whose naming this changed: the one it names now and
/// the one it named, or none of them where they are the same.
pub async fn set(conn: &mut PgConnection, namer: Namer<'_>, tool: Option<ToolId>) -> Result<Vec<ToolId>, Error> {
    let before = by(conn, namer).await?;
    if before == tool {
        return Ok(Vec::new());
    }
    if before.is_some() {
        let query = match namer {
            Namer::Account(id) => sqlx::query("DELETE FROM diverge.tools_named WHERE account = $1").bind(id.0),
            Namer::AgentTemplate(id) => sqlx::query("DELETE FROM diverge.tools_named WHERE agents_template = $1").bind(id),
            Namer::ToolTemplate(id) => sqlx::query("DELETE FROM diverge.tools_named WHERE tools_template = $1").bind(id),
        };
        query.execute(&mut *conn).await?;
    }
    if let Some(tool) = tool {
        let query = match namer {
            Namer::Account(id) => sqlx::query("INSERT INTO diverge.tools_named (tool, account) VALUES ($1, $2)").bind(tool.0).bind(id.0),
            Namer::AgentTemplate(id) => sqlx::query("INSERT INTO diverge.tools_named (tool, agents_template) VALUES ($1, $2)").bind(tool.0).bind(id),
            Namer::ToolTemplate(id) => sqlx::query("INSERT INTO diverge.tools_named (tool, tools_template) VALUES ($1, $2)").bind(tool.0).bind(id),
        };
        query.execute(&mut *conn).await?;
    }
    Ok(before.into_iter().chain(tool).collect())
}

/// Whether anything names the tool.
pub async fn is(conn: &mut PgConnection, tool: ToolId) -> Result<bool, Error> {
    Ok(sqlx::query("SELECT 1 FROM diverge.tools_named WHERE tool = $1 LIMIT 1").bind(tool.0).fetch_optional(&mut *conn).await?.is_some())
}

/// Every tool something names, each once.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<ToolId>, Error> {
    let tools: Vec<i64> = sqlx::query_scalar("SELECT DISTINCT tool FROM diverge.tools_named").fetch_all(&mut *conn).await?;
    Ok(tools.into_iter().map(ToolId).collect())
}

/// Everything that names any of `tools`, in the order each came to.
pub async fn of(conn: &mut PgConnection, tools: &[ToolId]) -> Result<Named, Error> {
    let tools: Vec<i64> = tools.iter().map(|tool| tool.0).collect();
    let rows = sqlx::query(
        "SELECT a.issuer, a.subject, n.agents_template, n.tools_template \
         FROM diverge.tools_named n LEFT JOIN diverge.accounts a ON a.id = n.account \
         WHERE n.tool = ANY($1) ORDER BY n.seq",
    )
    .bind(&tools)
    .fetch_all(&mut *conn)
    .await?;
    let mut named = Named::default();
    for row in &rows {
        let (issuer, subject): (Option<String>, Option<String>) = (row.try_get("issuer")?, row.try_get("subject")?);
        if let (Some(issuer), Some(subject)) = (issuer, subject) {
            named.accounts.push(Identity { issuer, subject });
        }
        named.agent_templates.extend(row.try_get::<Option<String>, _>("agents_template")?);
        named.tool_templates.extend(row.try_get::<Option<String>, _>("tools_template")?);
    }
    Ok(named)
}
