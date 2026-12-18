//! Reasoning effort for Antigravity CLI (`--effort`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How much reasoning effort the model should spend before answering,
/// passed to `agy --effort`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    /// Least reasoning effort.
    Low,
    /// Balanced reasoning effort.
    #[default]
    Medium,
    /// High reasoning effort.
    High,
    /// Extra-high reasoning effort (supported on models such as Gemini 4 Neon).
    Xhigh,
    /// Maximum reasoning effort supported by the model.
    Max,
}

impl Effort {
    /// The CLI flag value for `agy --effort`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        }
    }
}
