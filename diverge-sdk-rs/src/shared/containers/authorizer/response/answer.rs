//! The program's answer.

use serde::{Deserialize, Serialize};

/// What the program says: `{"authorized":true}`,
/// `{"authorized":false}`, or `{"authorized":false,"message":"…"}`. The
/// body of its `2xx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerAnswer")]
pub struct Answer {
    /// Whether the request may be served.
    pub authorized: bool,
    /// What the requester is told with a refusal: what it may do instead,
    /// say. Read only where `authorized` is `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
