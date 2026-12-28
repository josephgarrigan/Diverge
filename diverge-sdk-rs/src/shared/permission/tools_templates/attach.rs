//! The actions that give an agent a tool, and take one from it.

use serde::{Deserialize, Serialize};

/// What a grant allows over a tool template and an agent together:
/// changing which tools the agent's record lists. Snake case on the
/// wire: `"attach"`, `"detach"`.
///
/// Each is what the endpoint of its name takes:
/// [`agents::attach`](crate::civilization::endpoints::agents::attach) and
/// [`agents::detach`](crate::civilization::endpoints::agents::detach).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ToolsTemplatesAttach")]
#[serde(rename_all = "snake_case")]
pub enum Attach {
    /// List the template on the agent: the agent has the tool made
    /// from it.
    Attach,
    /// Take the template off the agent's list.
    Detach,
}
