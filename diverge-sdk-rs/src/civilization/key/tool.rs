//! One tool, once and for all.

use serde::{Deserialize, Serialize};

use super::Owner;

/// One tool, once and for all: the template it was made from, by id,
/// and whose it is — the agent, itself once and for all, for a tool
/// whose image's `scope` is `instance`; nobody in particular for one
/// whose `scope` is `template`; another civilization for a tool that civilization
/// runs. One JSON object: `{"template":…,"owner":…}`. See
/// [`reference::Tool`](crate::civilization::reference::Tool), the form a
/// request names one by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Tool {
    /// The tool template it was made from, by id — the hash of the
    /// template's canonical bytes.
    pub template: String,
    /// Whose it is: see [`Owner`].
    pub owner: Owner,
}
