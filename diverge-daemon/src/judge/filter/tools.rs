//! The tools filter, as a test.

use chrono::{DateTime, Utc};
use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::tools::list::client::request::Filter;
use diverge_sdk::daemon::endpoints::tools::list::server::response::Attached;
use diverge_sdk::daemon::key;
use diverge_sdk::daemon::reference;
use diverge_sdk::shared::containers::info::{Mode, Scope};

use crate::store::ToolId;
use crate::store::tools::{RemoteTool, Tool};

/// The row a tool is: this daemon's, or another daemon's.
#[derive(Clone, Copy)]
pub enum What<'a> {
    /// A tool this daemon runs.
    Here(&'a Tool),
    /// Another daemon's, which an agent here lists.
    Remote(&'a RemoteTool),
}

/// What a tool is, as a filter and a grant see it: its
/// row, whose it is, the agents that have it now, and whether its
/// container — or, for another daemon's, this daemon's connect to it —
/// is up.
pub struct Facts<'a> {
    /// The row.
    pub what: What<'a>,
    /// Whose it is, as the wire names it.
    pub owner: &'a key::Owner,
    /// The agents that have it, declared or listed, in order.
    pub attached: &'a [Attached],
    /// Whether it runs now.
    pub deployed: bool,
}

impl Facts<'_> {
    /// The row's id.
    pub fn id(&self) -> ToolId {
        match self.what {
            What::Here(tool) => tool.id,
            What::Remote(tool) => tool.id,
        }
    }

    /// The tool template, by id.
    pub fn template(&self) -> &str {
        match self.what {
            What::Here(tool) => &tool.template,
            What::Remote(tool) => &tool.template,
        }
    }

    /// Who made the row.
    fn creator(&self) -> &Creator {
        match self.what {
            What::Here(tool) => &tool.creator,
            What::Remote(tool) => &tool.creator,
        }
    }

    /// When the row was made.
    fn created(&self) -> DateTime<Utc> {
        match self.what {
            What::Here(tool) => tool.created,
            What::Remote(tool) => tool.created,
        }
    }

    /// Its tags: none for another daemon's tool, which carries none.
    fn tags(&self) -> &[String] {
        match self.what {
            What::Here(tool) => &tool.tags,
            What::Remote(_) => &[],
        }
    }

    /// How it is kept running: its image's to say, and unknown here
    /// for another daemon's tool.
    fn mode(&self) -> Option<Mode> {
        match self.what {
            What::Here(tool) => Some(tool.document.mode),
            What::Remote(_) => None,
        }
    }

    /// How far it is shared: its image's to say, and for another
    /// daemon's tool what its listing says.
    fn scope(&self) -> Scope {
        match self.what {
            What::Here(tool) => tool.scope,
            What::Remote(tool) => tool.scope(),
        }
    }
}

/// Whether the tool passes `filter`. The rules:
///
/// 1. **`agents` is every one of them**: a tool passes when each agent
///    named is among those that have it, by name.
/// 2. **`owners` is any one of them**, an agent reference matched by
///    name or once and for all, and another daemon by the place the
///    listing named.
/// 3. **`declared` and `listed`** are whether any agent has it that
///    way; `in_use` whether it runs.
/// 4. **Another daemon's tool has no mode and no tags.** A filter
///    that names a mode or a tag passes none. Its scope is what its
///    listing says: `instance` where the listing names the agent that
///    owns it there, `template` where it names none.
pub fn test(filter: &Filter, facts: &Facts<'_>) -> bool {
    let tags = facts.tags();
    (filter.tools.is_empty() || filter.tools.iter().any(|key| key.template == facts.template() && owned(facts.owner, &key.owner)))
        && (filter.ids.is_empty() || filter.ids.iter().any(|id| id == facts.template()))
        && (filter.owners.is_empty() || filter.owners.iter().any(|wanted| owned_by(facts.owner, wanted)))
        && (filter.creators.is_empty() || filter.creators.contains(facts.creator()))
        && (filter.modes.is_empty() || facts.mode().is_some_and(|mode| filter.modes.contains(&mode)))
        && (filter.scopes.is_empty() || filter.scopes.contains(&facts.scope()))
        && filter.declared.is_none_or(|wanted| facts.attached.iter().any(|attached| attached.declared.is_some()) == wanted)
        && filter.listed.is_none_or(|wanted| facts.attached.iter().any(|attached| attached.listed) == wanted)
        && filter
            .agents
            .iter()
            .all(|wanted| facts.attached.iter().any(|attached| attached.agent.name.as_ref() == Some(wanted)))
        && filter.in_use.is_none_or(|wanted| facts.deployed == wanted)
        && filter.all_tags.iter().all(|tag| tags.contains(tag))
        && (filter.any_tags.is_empty() || filter.any_tags.iter().any(|tag| tags.contains(tag)))
        && filter.created_from.is_none_or(|from| facts.created() >= from)
        && filter.created_to.is_none_or(|to| facts.created() <= to)
}

/// Whether the owner is the one the reference names: an agent by its
/// name as it is called now or by its template and index, nobody, or
/// another daemon by the place.
pub fn owned_by(owner: &key::Owner, reference: &reference::Owner) -> bool {
    match (owner, reference) {
        (key::Owner::Agent(agent), reference::Owner::Agent(reference::Agent::Name { name })) => agent.name.as_ref() == Some(name),
        (key::Owner::Agent(agent), reference::Owner::Agent(reference::Agent::TemplateIndex { template, index })) => {
            &agent.template == template && agent.index == *index
        }
        (key::Owner::Template, reference::Owner::Template) => true,
        (key::Owner::Daemon(place), reference::Owner::Daemon(wanted)) => place == wanted,
        _ => false,
    }
}

/// Whether `owner` is the one a listed tool's key names: an agent by
/// its template and index, or nobody.
fn owned(owner: &key::Owner, wanted: &diverge_sdk::shared::permission::tools::Owner) -> bool {
    use diverge_sdk::shared::permission::tools::Owner;
    match (owner, wanted) {
        (key::Owner::Agent(agent), Owner::Agent(key)) => agent.template == key.template && agent.index == key.index,
        (key::Owner::Template, Owner::Template) => true,
        _ => false,
    }
}
