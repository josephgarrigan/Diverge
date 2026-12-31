//! The three answers a scope that carries bytes shares with every
//! other: no such thing, unauthorized, or the civilization's own error.

use diverge_sdk::shared::error::Error;
use serde::Serialize;

/// An answer that is not the exchange's result: printed as the
/// civilization's own frame would be — `"not_found"`, `"unauthorized"`,
/// `{"error":…}` — by the shapes that print lines of their own beside
/// it, the download and the connect.
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// No such thing is the one named.
    NotFound,
    /// The account's authorizer refused it.
    Unauthorized,
    /// The account's authorizer gave no answer, and why.
    UnauthorizedWithError(Error),
    /// The account's authorizer refused the request, and what it said.
    UnauthorizedWithMessage(String),
    /// The civilization's own failure.
    Error(Error),
}
