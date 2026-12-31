//! Reading an agent off a row.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::agents::list::server::response::Listing;
use diverge_sdk::civilization::agent_log::Identity;
use sqlx::Row as _;
use sqlx::postgres::PgRow;
use sqlx::types::Json;

use super::Agent;
use crate::store::{AgentId, Error};

/// The columns every agent query selects, and the tools it has, read
/// off its template and its holds rather than kept twice: the tool
/// templates its template lists, in that order; and the templates of
/// every tool it has, in the order it came to have them.
pub(super) const SELECT: &str = "SELECT id, template, index, name, \
     last_provider, last_deployed, last_active, tags, created, creator, \
     ARRAY(SELECT l.tools_template FROM diverge.agents_templates_tools l \
           WHERE l.agents_template = diverge.agents.template ORDER BY l.place) AS given, \
     ARRAY(SELECT t.template FROM diverge.tools_holds a JOIN diverge.tools t ON t.id = a.tool \
           WHERE a.agent = diverge.agents.id ORDER BY a.seq) AS had \
     FROM diverge.agents";

/// The order: oldest first.
pub(super) const ORDER: &str = "ORDER BY created, id";

/// The agent a row of [`SELECT`] holds.
pub(super) fn agent(row: &PgRow) -> Result<Agent, Error> {
    let index: i64 = row.try_get("index")?;
    let last_provider: Option<Json<Identity>> = row.try_get("last_provider")?;
    let Json(creator): Json<Creator> = row.try_get("creator")?;
    let created: DateTime<Utc> = row.try_get("created")?;
    let given: Vec<String> = row.try_get("given")?;
    let had: Vec<String> = row.try_get("had")?;
    let tools: BTreeMap<String, Listing> = had.into_iter().filter(|template| !given.contains(template)).map(|template| (template, Listing::default())).collect();
    Ok(Agent {
        id: AgentId(row.try_get("id")?),
        template: row.try_get("template")?,
        index: u64::try_from(index).unwrap_or(0),
        name: row.try_get("name")?,
        last_provider: last_provider.map(|Json(identity)| identity),
        last_deployed: row.try_get("last_deployed")?,
        last_active: row.try_get("last_active")?,
        tags: row.try_get("tags")?,
        created,
        creator,
        given,
        tools,
    })
}
