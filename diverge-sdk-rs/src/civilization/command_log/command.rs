//! One request a requester put to the civilization, as its log keeps it.

use serde::{Deserialize, Serialize};

use crate::civilization::authorizer::Authorizer;
use crate::shared::error::Error;

/// One request: where it went, what it said, and what the requester's
/// authorizer made of it. See the [rules](super).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Command {
    /// The request's path, as the civilization names it: `agents/message`,
    /// `agents/templates/create`, `logs/list`.
    pub path: String,
    /// The request's body, a template's arguments replaced (rule 2).
    pub request: serde_json::Value,
    /// What it was put to (rule 3).
    pub authorizer: Authorizer,
    /// Whether it was authorized (rule 4).
    pub authorized: bool,
    /// Why the authorizer gave no answer (rule 4). Absent when it gave
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorizer_error: Option<Error>,
    /// What the authorizer said with its refusal (rule 4). Absent when
    /// it said nothing more, or did not refuse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorizer_message: Option<String>,
}
