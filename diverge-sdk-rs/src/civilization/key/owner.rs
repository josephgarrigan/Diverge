//! Whose a tool is: one agent's, or nobody's.

use serde::{Deserialize, Serialize};

use super::Agent;

/// Whose a tool is, as the civilization answers it: the one agent it is for,
/// once and for all, where its image's `scope` is `instance`; nobody
/// in particular, where it is `template`. Externally tagged on the
/// wire, snake case: `{"agent":{"template":…,"index":…}}` or the string
/// `"template"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The one agent, once and for all: a tool's whose template's
    /// image's `scope` is `instance`.
    Agent(Agent),
    /// Nobody in particular: a tool's whose template's image's `scope`
    /// is `template`.
    Template,
}
