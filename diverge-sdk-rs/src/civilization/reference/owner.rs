//! Whose a tool is: one agent's, or nobody's.

use serde::{Deserialize, Serialize};

use super::Agent;

/// Whose a tool is, as its image's `scope` says: the one agent it is
/// for, where the `scope` is `instance`, or nobody in particular, where
/// it is `template`, every agent that has it being served the one. The
/// agent is named either way, by name or once and for all: see
/// [`Agent`]. Externally tagged on the wire, snake case:
/// `{"agent":{"name":…}}` or `{"agent":{"template":…,"index":…}}`, or
/// the string `"template"`. The civilization answers the once-and-for-all
/// form, as [`key::Owner`](crate::civilization::key::Owner).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The one agent: a tool's whose template's image's `scope` is
    /// `instance`.
    Agent(Agent),
    /// Nobody in particular: a tool's whose template's image's `scope`
    /// is `template`, of which the template has at most one.
    Template,
}
