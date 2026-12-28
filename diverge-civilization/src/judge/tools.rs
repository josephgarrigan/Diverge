//! Judging requests over tools.
//!
//! The shape of [`accounts`](super::accounts) less the making action,
//! which a tool has none of: an action over a tool is
//! allowed by a grant that holds it and whose `within` reaches the
//! tool — `any`, or the family's list filter as
//! [`filter::tools::test`] reads it, over the [`Facts`] of
//! the row, its owner, the agents attached to it and its run, which
//! the caller knows — or, an agent's, by an action held within
//! `attached` where the agent's latest registration declared the
//! tool; a tagging action by a grant that holds it,
//! reaches the tool, and covers every tag named.

use diverge_sdk::civilization::endpoints::tools::list::client::request::Filter;
use diverge_sdk::civilization::grant::tools::{Over, Permission};
use diverge_sdk::civilization::grant::{Tagging, Within};

use super::Standing;
use super::filter::{self, tools::Facts};

/// Whether the standing holds `action` over any tool at
/// all.
pub fn holds(standing: &Standing, action: Over) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_hold(action)
        || standing.own_tools_hold(action)
        || standing
            .tools()
            .any(|permission| matches!(permission, Permission::Over { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may do `action` to the tool the facts
/// describe.
pub fn over(standing: &Standing, action: Over, facts: &Facts<'_>) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tool(action, facts.id())
        || standing.own_tool(action, facts.id())
        || standing.tools().any(|permission| match permission {
            Permission::Over { actions, within } => actions.contains(&action) && reaches(within, facts),
            Permission::Tags { .. } => false,
        })
}

/// Whether the standing holds the tagging `action` over any dependency
/// tool at all.
pub fn holds_tagging(standing: &Standing, action: Tagging) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tools_tagging_hold(action)
        || standing.own_tools_tagging_hold(action)
        || standing
            .tools()
            .any(|permission| matches!(permission, Permission::Tags { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may put `tags` on the tool, or take them
/// off, as `action` says.
pub fn tagging(standing: &Standing, action: Tagging, facts: &Facts<'_>, tags: &[String]) -> bool {
    if standing.admin() {
        return true;
    }
    standing.attached_tool_tagging(action, facts.id(), tags)
        || standing.own_tool_tagging(action, facts.id(), tags)
        || standing.tools().any(|permission| match permission {
            Permission::Tags {
                actions,
                within,
                tags: scope,
            } => actions.contains(&action) && reaches(within, facts) && covers(scope, tags),
            Permission::Over { .. } => false,
        })
}

/// Whether a grant's `within` reaches the tool.
fn reaches(within: &Within<Filter>, facts: &Facts<'_>) -> bool {
    match within {
        Within::Any => true,
        Within::Only(filter) => filter::tools::test(filter, facts),
    }
}

/// Whether a grant's tag scope names every one of `tags`.
fn covers(scope: &Within<Vec<String>>, tags: &[String]) -> bool {
    match scope {
        Within::Any => true,
        Within::Only(allowed) => tags.iter().all(|tag| allowed.contains(tag)),
    }
}
