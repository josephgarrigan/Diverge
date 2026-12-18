//! Arguments for `diverge-tool-antigravity`.

use serde::{Deserialize, Serialize};

/// Which Antigravity Google account this tool hosts, and which agent image
/// digest it serves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
    /// Operator-chosen label for the Google account shared by attached agents.
    #[schemars(length(min = 1))]
    pub account_name: String,
    /// Digest (`sha256:...`) of the `antigravity` agent image allowed to call `/api`.
    #[schemars(length(min = 1))]
    pub agent: String,
}
