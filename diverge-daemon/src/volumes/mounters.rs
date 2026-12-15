//! Which records name a volume in their mounts.

use diverge_sdk::daemon::key;
use diverge_sdk::daemon::reference;
use sqlx::PgConnection;

use crate::containers::effective::Effective;
use crate::store::agents::Agent;
use crate::store::{self, agents, agents_templates, tools, tools_templates};

/// Whether a live template of either family names the volume in its
/// own provider's volume mounts or in a FUSE mount of its own. Such a
/// template holds the volume whether or not anything was made from
/// it: the volume is deleted only after the template is.
pub async fn templated(conn: &mut PgConnection, volume: &reference::Volume) -> Result<bool, store::Error> {
    let named = |effective: Effective| effective.volumes().contains(volume);
    for record in agents_templates::all(conn).await? {
        if named(Effective::of(&record.template, None, &[], &[], &[])) {
            return Ok(true);
        }
    }
    for record in tools_templates::all(conn).await? {
        if named(Effective::of_dependency(&record.template)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The agents and the tools that name the volume in the mounts in
/// effect for them, running or not, as keys: the agents, oldest
/// record first; then the tools, oldest first. The rules:
///
/// 1. **An agent** names what its template names
///    and what it names of its own, as [`Effective`] puts them
///    together. A template alone is no mounter: only a record made
///    from it mounts anything, and [`templated`] is what says a
///    template holds a volume. A record whose template is not live is
///    not counted; no template is deleted while a record names it.
/// 2. **A tool** names what its template names, and is counted for
///    as long as it is on record: a tool nothing has is removed, and
///    names nothing. Another daemon's tool mounts nothing here.
pub async fn mounters(conn: &mut PgConnection, volume: &reference::Volume) -> Result<(Vec<key::Agent>, Vec<key::Tool>), store::Error> {
    // Rule 1.
    let agent_templates = agents_templates::all(conn).await?;
    let records = agents::all(conn).await?;
    let agents = records
        .iter()
        .filter(|agent| {
            agent_templates
                .iter()
                .find(|template| template.id == agent.template)
                .is_some_and(|template| Effective::of_agent(&template.template, agent).volumes().contains(volume))
        })
        .map(Agent::key)
        .collect();
    // Rule 2: every tool of this daemon's on record, by its
    // template's mounts.
    let mut tools: Vec<key::Tool> = Vec::new();
    for tool in tools::all(conn).await? {
        if !Effective::of_dependency(&tool.declared).volumes().contains(volume) {
            continue;
        }
        let owner = records.iter().find(|agent| Some(agent.id) == tool.owner_agent);
        if let Some(key) = tool.key(owner) {
            tools.push(key);
        }
    }
    Ok((agents, tools))
}
