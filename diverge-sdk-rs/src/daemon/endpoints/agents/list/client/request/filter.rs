//! What narrows a list of agents.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::daemon::creator::Creator;

use super::Active;

/// The filter over agents: every member optional, and every one given a
/// condition a agent passes or does not. In a [list
/// request](super::Frame) it is flattened into the request and narrows
/// what the daemon sends. A filter with no member given passes every
/// agent.
///
/// # Any one of, every one of
///
/// A member that lists candidates matches a agent that is any one of
/// them, or was made by any one of them; `all_tags` a agent that
/// carries every one of them, `any_tags` one that carries any one of
/// them. An empty list is absent, and matches every agent.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Filter {
    /// Exactly these agents, each by what names it once and for all:
    /// the template it was made from and its index. See
    /// [`Key`](crate::shared::permission::agents::Key). Absent when
    /// empty, and then any agent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<crate::shared::permission::agents::Key>,
    /// Any one of these names, as a create gave them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// Made from any one of these templates, by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub templates: Vec<String>,
    /// Made by any one of these, directly: see
    /// [`Creator`](crate::daemon::creator::Creator). Absent when empty,
    /// and then made by anybody.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creators: Vec<Creator>,
    /// Whether active — working, a loop running — now, `true`, or not,
    /// `false`, or ever: `"ever"`, active at some time, or `"never"`,
    /// the agents that have never run a loop. See [`Active`]. Absent,
    /// any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<Active>,
    /// Whether deployed — its container up — `true`, or not, `false`;
    /// absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deployed: Option<bool>,
    /// Having a tool of any one of these tool templates, by id: an
    /// agent whose LAST registration declared one of them, as its
    /// `dependencies` say, or whose record lists one, as its `tools`
    /// say — another daemon's tool among them. Absent when empty, and
    /// then whatever tools it has, or none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_templates: Vec<String>,
    /// Every one of these among the agent's tags, as
    /// [`tag`](crate::daemon::endpoints::agents::tag) put them. Absent
    /// when empty, and then any tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all_tags: Vec<String>,
    /// Any one of these among the agent's tags, as
    /// [`tag`](crate::daemon::endpoints::agents::tag) put them; with
    /// `all_tags`, both hold. Absent when empty, and then any tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any_tags: Vec<String>,
    /// The earliest `created` to list, inclusive; absent, no earliest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_from: Option<DateTime<Utc>>,
    /// The latest `created` to list, inclusive; absent, no latest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_to: Option<DateTime<Utc>>,
}

/// As a grant's `within`: `agents` and `names` name records, and
/// `all_tags` and `any_tags` are the tags. Every other member narrows.
impl crate::shared::permission::Only for Filter {
    fn mixed(&self) -> Option<&'static str> {
        crate::shared::permission::mixed(&[!self.agents.is_empty(), !self.names.is_empty()], !self.all_tags.is_empty() || !self.any_tags.is_empty())
    }
}
