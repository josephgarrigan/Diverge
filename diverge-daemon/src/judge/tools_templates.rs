//! Judging requests over tool templates.
//!
//! The shape of [`accounts`](super::accounts): a making action is held
//! or it is not; an action over a template is allowed by a grant that
//! holds it and whose `within` reaches the template — `any`, or the
//! family's list filter as [`filter::tools_templates::test`] reads it, with
//! whether some tool was made from the template, which the caller
//! knows; a tagging action by a grant that holds it, reaches the
//! template, and covers every tag named. A container's action held
//! within `attached` is allowed where the template is one `attached`
//! reaches, and held at all while it reaches any: see
//! [`Standing`].

use diverge_sdk::daemon::endpoints::tools::templates::list::client::request::Filter;
use diverge_sdk::daemon::grant::tools_templates::{Attach, Make, Over, Permission};
use diverge_sdk::daemon::grant::{AttachingAgents, AttachingTemplates, Tagging, Within};

use super::filter;
use super::{AgentState, Standing};
use crate::store::agents::Agent;
use crate::store::tools_templates::Record;

/// Whether the standing may create a tool template.
pub fn create(standing: &Standing) -> bool {
    if standing.admin() {
        return true;
    }
    standing
        .tools_templates()
        .any(|permission| matches!(permission, Permission::Make(makes) if makes.contains(&Make::Create)))
}

/// Whether the standing holds `action` over any tool template at all.
pub fn holds(standing: &Standing, action: Over) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_templates_hold(action)
        || standing
            .tools_templates()
            .any(|permission| matches!(permission, Permission::Over { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may do `action` to `record`, given whether
/// some tool was made from it.
pub fn over(standing: &Standing, action: Over, record: &Record, in_use: bool) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_template(action, &record.id)
        || standing.tools_templates().any(|permission| match permission {
            Permission::Over { actions, within } => actions.contains(&action) && reaches(within, record, in_use),
            _ => false,
        })
}

/// Whether the standing holds the tagging `action` over any tool
/// template at all.
pub fn holds_tagging(standing: &Standing, action: Tagging) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_templates_tagging_hold(action)
        || standing
            .tools_templates()
            .any(|permission| matches!(permission, Permission::Tags { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may put `tags` on `record`, or take them off,
/// as `action` says.
pub fn tagging(standing: &Standing, action: Tagging, record: &Record, in_use: bool, tags: &[String]) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_template_tagging(action, &record.id, tags)
        || standing.tools_templates().any(|permission| match permission {
            Permission::Tags {
                actions,
                within,
                tags: scope,
            } => actions.contains(&action) && reaches(within, record, in_use) && covers(scope, tags),
            _ => false,
        })
}

/// Whether a grant's `within` reaches the template.
fn reaches(within: &Within<Filter>, record: &Record, in_use: bool) -> bool {
    match within {
        Within::Any => true,
        Within::Only(filter) => filter::tools_templates::test(filter, record, in_use),
    }
}

/// Whether a grant's tag scope names every one of `tags`.
fn covers(scope: &Within<Vec<String>>, tags: &[String]) -> bool {
    match scope {
        Within::Any => true,
        Within::Only(allowed) => tags.iter().all(|tag| allowed.contains(tag)),
    }
}

/// What an agent's `tools` may gain or lose: a tool template of this
/// daemon's, with whether some tool is made from it; or another
/// daemon's tool, of whose template this daemon has only the id.
#[derive(Debug, Clone, Copy)]
pub enum Attached<'a> {
    /// A template on record here.
    Here {
        /// The template.
        record: &'a Record,
        /// Whether some tool is made from it.
        in_use: bool,
    },
    /// Another daemon's tool, by its template's id.
    Remote(&'a str),
}

/// Whether the standing holds the attach `action` over any tool
/// template and any agent at all.
pub fn holds_attach(standing: &Standing, action: Attach) -> bool {
    if standing.admin() {
        return true;
    }
    standing
        .tools_templates()
        .any(|permission| matches!(permission, Permission::Attach { actions, .. } if actions.contains(&action)))
        || standing.attaching().iter().any(|attaching| attaching.actions.contains(&action))
}

/// Whether the standing may give `agent` the tool of `template`, or
/// take it, as `action` says. The rules:
///
/// 1. **One grant reaches both.** The standing is allowed where one
///    attach grant it holds has the action, reaches the template and
///    reaches the agent. One grant that reaches the template and
///    another that reaches the agent allow nothing together.
/// 2. **A template of this daemon's** is reached as any action over it
///    is: by `any`, or by the tool templates' list filter read as a
///    test.
/// 3. **Another daemon's tool** has no template here to test: it is
///    reached by `any`, or by a filter that names its template's id
///    among its `ids` and gives no other member.
/// 4. **A container's words.** A grant a container's program declared
///    reaches, over templates, by `attached` the template of every
///    tool of this daemon the agent has; and over agents, by
///    `attached` the agents that have the tool the container is, and
///    by `self` the agent the container is. Its other reaches are a
///    daemon grant's.
pub fn attach(standing: &Standing, action: Attach, template: Attached<'_>, agent: &Agent, state: AgentState) -> bool {
    if standing.admin() {
        return true;
    }
    standing.tools_templates().any(|permission| match permission {
        Permission::Attach { actions, within, agents } => actions.contains(&action) && reaches_attached(within, template) && super::agents::reaches(agents, agent, state),
        _ => false,
    }) || standing.attaching().iter().any(|attaching| {
        attaching.actions.contains(&action)
            && match &attaching.templates {
                AttachingTemplates::Attached => match template {
                    Attached::Here { record, .. } => standing.is_attached_tools_template(&record.id),
                    Attached::Remote(_) => false,
                },
                AttachingTemplates::Within(within) => reaches_attached(within, template),
            }
            && match &attaching.agents {
                AttachingAgents::Attached => standing.is_attached_agent(agent.id),
                AttachingAgents::Itself => standing.is_itself(agent.id),
                AttachingAgents::Within(within) => super::agents::reaches(within, agent, state),
            }
    })
}

/// Rules 2 and 3 of [`attach`].
fn reaches_attached(within: &Within<Filter>, template: Attached<'_>) -> bool {
    match (within, template) {
        (Within::Any, _) => true,
        (Within::Only(filter), Attached::Here { record, in_use }) => filter::tools_templates::test(filter, record, in_use),
        (Within::Only(filter), Attached::Remote(id)) => {
            filter.ids.iter().any(|named| named == id)
                && filter.creators.is_empty()
                && filter.in_use.is_none()
                && filter.all_tags.is_empty()
                && filter.any_tags.is_empty()
                && filter.created_from.is_none()
                && filter.created_to.is_none()
        }
    }
}
