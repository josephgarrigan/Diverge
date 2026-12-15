//! The actions that give an agent a tool, and take one from it.

use serde::{Deserialize, Serialize};

/// What a grant allows over a tool template and an agent together:
/// changing which tools the agent's record lists. Snake case on the
/// wire: `"attach"`, `"detach"`.
///
/// Each names no endpoint of its own: it is an
/// [`agents::edit`](crate::daemon::endpoints::agents::edit) that adds
/// a template to the agent's `tools`, or takes one out.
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
