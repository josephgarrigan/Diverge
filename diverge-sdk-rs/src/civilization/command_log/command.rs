//! One request a requester put to the civilization, as its log keeps it.

use serde::{Deserialize, Serialize};

/// One request: where it went, what it said, and whether the civilization
/// let it through. See the [rules](super).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Command {
    /// The request's path, as the civilization names it: `agents/message`,
    /// `agents/templates/create`, `logs`.
    pub path: String,
    /// The request's body, a template's arguments replaced (rule 2).
    pub request: serde_json::Value,
    /// Whether the civilization let it through (rule 3).
    pub allowed: bool,
}
