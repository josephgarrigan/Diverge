//! Making a tool.

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::shared::containers::info::Scope;
use sqlx::PgConnection;
use sqlx::types::Json;

use super::{Tool, by_scope, scope_name};
use crate::store::{AgentId, Error};

/// A tool to be made.
#[derive(Debug, Clone)]
pub struct New<'a> {
    /// The tool template, by id.
    pub template: &'a str,
    /// The image's scope: whose the tool is.
    pub scope: Scope,
    /// The agent that owns it, where the scope is `instance`.
    pub owner_agent: Option<AgentId>,
    /// Who makes it.
    pub creator: &'a Creator,
}

/// The tool made. That there is none yet, and that it may be made, is
/// [`made`](crate::containers::deploy::made)'s to say, the one way a
/// tool comes to be; the template's lock is held meanwhile: see
/// [`lock`](super::lock).
pub async fn create(conn: &mut PgConnection, new: &New<'_>) -> Result<Tool, Error> {
    sqlx::query("INSERT INTO diverge.tools (template, scope, owner_agent, creator) VALUES ($1, $2, $3, $4)")
        .bind(new.template)
        .bind(scope_name(new.scope))
        .bind(new.owner_agent.map(|agent| agent.0))
        .bind(Json(new.creator))
        .execute(&mut *conn)
        .await?;
    by_scope(conn, new.template, new.scope, new.owner_agent, false)
        .await?
        .ok_or_else(|| Error::Json(serde::de::Error::custom("the tool made is not there")))
}
