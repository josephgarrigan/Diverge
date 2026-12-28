//! The tools filter, as a test.

use diverge_sdk::civilization::endpoints::tools::list::client::request::Filter;
use diverge_sdk::civilization::endpoints::tools::list::server::response::Attached;
use diverge_sdk::civilization::key;
use diverge_sdk::civilization::reference;

use crate::store::ToolId;
use crate::store::tools::Tool;

/// What a tool is, as a filter and a grant see it: its row, whose it
/// is, the agents that have it now, and whether its container is up.
pub struct Facts<'a> {
    /// The row.
    pub tool: &'a Tool,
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
        self.tool.id
    }

    /// The tool template, by id.
    pub fn template(&self) -> &str {
        &self.tool.template
    }
}

/// Whether the tool passes `filter`. The rules:
///
/// 1. **`agents` is every one of them**: a tool passes when each agent
///    named is among those that have it, by name.
/// 2. **`owners` is any one of them**, an agent reference matched by
///    name or once and for all.
/// 3. **`declared` and `listed`** are whether any agent has it that
///    way; `in_use` whether it runs.
pub fn test(filter: &Filter, facts: &Facts<'_>) -> bool {
    let tool = facts.tool;
    let tags = &tool.tags;
    (filter.tools.is_empty() || filter.tools.iter().any(|key| key.template == facts.template() && owned(facts.owner, &key.owner)))
        && (filter.ids.is_empty() || filter.ids.iter().any(|id| id == facts.template()))
        && (filter.owners.is_empty() || filter.owners.iter().any(|wanted| owned_by(facts.owner, wanted)))
        && (filter.creators.is_empty() || filter.creators.contains(&tool.creator))
        && (filter.modes.is_empty() || filter.modes.contains(&tool.document.mode))
        && (filter.scopes.is_empty() || filter.scopes.contains(&tool.scope))
        && filter.declared.is_none_or(|wanted| facts.attached.iter().any(|attached| attached.declared.is_some()) == wanted)
        && filter.listed.is_none_or(|wanted| facts.attached.iter().any(|attached| attached.listed) == wanted)
        && filter
            .agents
            .iter()
            .all(|wanted| facts.attached.iter().any(|attached| attached.agent.name.as_ref() == Some(wanted)))
        && filter.in_use.is_none_or(|wanted| facts.deployed == wanted)
        && filter.all_tags.iter().all(|tag| tags.contains(tag))
        && (filter.any_tags.is_empty() || filter.any_tags.iter().any(|tag| tags.contains(tag)))
        && filter.created_from.is_none_or(|from| tool.created >= from)
        && filter.created_to.is_none_or(|to| tool.created <= to)
}

/// Whether the owner is the one the reference names: an agent by its
/// name as it is called now or by its template and index, or nobody.
pub fn owned_by(owner: &key::Owner, reference: &reference::Owner) -> bool {
    match (owner, reference) {
        (key::Owner::Agent(agent), reference::Owner::Agent(reference::Agent::Name { name })) => agent.name.as_ref() == Some(name),
        (key::Owner::Agent(agent), reference::Owner::Agent(reference::Agent::TemplateIndex { template, index })) => {
            &agent.template == template && agent.index == *index
        }
        (key::Owner::Template, reference::Owner::Template) => true,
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
