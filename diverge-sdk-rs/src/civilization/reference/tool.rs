//! One tool, named by its template and whose it is.

use serde::{Deserialize, Serialize};

use super::Owner;

/// One tool: its template, by id, and whose it is — the one agent,
/// nobody in particular, or another civilization — see [`Owner`]. The pair
/// names the tool, which the
/// [`tools`](crate::civilization::endpoints::tools) list reports one item
/// for: a template that is none, and an owner the template has no tool
/// under, are each the request's `NotFound`. One JSON object:
/// `{"template":…,"owner":…}`.
///
/// A tool has no name of its own and no index: nothing makes one but
/// an agent's declaring or listing its template, and its template and
/// its owner are all there is to tell it by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The tool template, by id: the hash of its canonical bytes, as
    /// the [`tools`](crate::civilization::endpoints::tools) list reports it.
    pub template: String,
    /// Whose the tool is: see [`Owner`].
    pub owner: Owner,
}
