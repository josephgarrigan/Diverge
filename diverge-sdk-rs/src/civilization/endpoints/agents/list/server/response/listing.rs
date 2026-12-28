//! One tool an agent's record lists.

use serde::{Deserialize, Serialize};

/// One entry of an agent's `tools`: the empty object `{}`, keyed by
/// the id of the tool template the tool is made from. An object with
/// any member does not decode.
///
/// Whose the tool is, is not said here: its template's image says —
/// the agent's own where its `scope` is `instance`, and the one every
/// agent shares where it is `template`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Listing {}
