//! Whose a tool is, once and for all.

use serde::{Deserialize, Serialize};

use super::Agent;

/// Whose a tool is: the one agent it is for, or nobody in particular.
/// Externally tagged on the wire, snake case:
/// `{"agent":{"template":…,"index":…}}`, or the string `"template"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ExactOwner")]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The one agent: a tool's whose template's image's `scope` is
    /// `instance`.
    Agent(Agent),
    /// Nobody in particular: a tool's whose template's image's `scope`
    /// is `template`.
    Template,
}
