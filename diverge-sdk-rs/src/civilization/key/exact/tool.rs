//! One tool, once and for all.

use serde::{Deserialize, Serialize};

use super::Owner;

/// One tool, by the tool template it is made from and whose it is. One
/// JSON object, `{"template":…,"owner":…}`. No other member decodes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ExactTool")]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The tool template, by id.
    pub template: String,
    /// Whose the tool is: see [`Owner`].
    pub owner: Owner,
}
