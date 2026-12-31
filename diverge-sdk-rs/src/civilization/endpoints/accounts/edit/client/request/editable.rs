//! The account as a patch sees it.

use serde::{Deserialize, Serialize};

use crate::civilization::authorizer::Authorizer;

/// The members of an account an edit may change, as one JSON
/// document: what a patch is applied to, and what its result must be
/// again — every member present, a member the patch takes away read
/// as absent or empty, and no member this type does not have. The
/// identity is the account, and is not here: another identity is
/// another account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Editable {
    /// What the account is for, in words. `null`, none.
    #[serde(default)]
    pub description: Option<String>,
    /// What authorizes every request the account puts to the civilization:
    /// see [`authorizer`](crate::civilization::authorizer). Required: a
    /// patch replaces it, and cannot take it away.
    pub authorizer: Authorizer,
}
