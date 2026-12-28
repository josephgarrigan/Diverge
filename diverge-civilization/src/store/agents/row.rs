//! Reading an agent off a row.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::agents::list::server::response::Listing;
use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::shared::permission::Grant;
use sqlx::Row as _;
use sqlx::postgres::PgRow;
use sqlx::types::Json;

use super::Agent;
use crate::store::{AgentId, Error};

/// The columns every agent query selects, and the tools it has, read
/// off its holds and the tools that exist rather than kept twice: the
/// tool templates its last registration declared, each once, in the
/// order it first had them; and the templates of the tools its record
/// lists, in the order it first had them.
pub(super) const SELECT: &str = "SELECT id, template, index, name, permissions, \
     last_provider, last_deployed, last_active, tags, created, creator, \
     ARRAY(SELECT t.template FROM diverge.tools_holds a JOIN diverge.tools t ON t.id = a.tool \
           WHERE a.agent = diverge.agents.id AND a.declared IS NOT NULL GROUP BY t.template ORDER BY min(a.seq)) AS dependencies, \
     ARRAY(SELECT t.template FROM diverge.tools_holds a JOIN diverge.tools t ON t.id = a.tool \
           WHERE a.agent = diverge.agents.id AND a.listed ORDER BY a.seq) AS listed \
     FROM diverge.agents";

/// The order: oldest first.
pub(super) const ORDER: &str = "ORDER BY created, id";

/// The agent a row of [`SELECT`] holds.
pub(super) fn agent(row: &PgRow) -> Result<Agent, Error> {
    let index: i64 = row.try_get("index")?;
    let Json(permissions): Json<Vec<Grant>> = row.try_get("permissions")?;
    let last_provider: Option<Json<Identity>> = row.try_get("last_provider")?;
    let Json(creator): Json<Creator> = row.try_get("creator")?;
    let created: DateTime<Utc> = row.try_get("created")?;
    let listed: Vec<String> = row.try_get("listed")?;
    let tools: BTreeMap<String, Listing> = listed.into_iter().map(|template| (template, Listing::default())).collect();
    Ok(Agent {
        id: AgentId(row.try_get("id")?),
        template: row.try_get("template")?,
        index: u64::try_from(index).unwrap_or(0),
        name: row.try_get("name")?,
        permissions,
        last_provider: last_provider.map(|Json(identity)| identity),
        last_deployed: row.try_get("last_deployed")?,
        last_active: row.try_get("last_active")?,
        tags: row.try_get("tags")?,
        created,
        creator,
        dependencies: row.try_get("dependencies")?,
        tools,
    })
}
