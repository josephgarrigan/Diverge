//! A structured decision a caller sent, and who sent it.

use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::provider::endpoints::containers::agents::run::server::response::UserStructuredDecisionsChunk;

/// A structured decision as it landed: the chunk, the id the log gave
/// it, and who sent it.
///
/// The id is the log's, a whole number, and is how a
/// [`StructuredDecisionsResponse`](super::StructuredDecisionsResponse)
/// is read against the decision it answers: by the `key` the response
/// carries. The rules, for one agent's log:
///
/// 1. A decision takes one more than the highest id any decision or
///    response before it in the log has, or had until it was deleted,
///    and `0` where none has one,
///    and is open under its key — the later, where two open decisions
///    have one key — until the agent ceases to work: an `inactive` or
///    an `undeployed` in the log closes every one.
/// 2. A response whose `key` is an open decision's takes that
///    decision's id, and the decision is open no more.
/// 3. Any other response — one with no `key`, or a key no open
///    decision has: never asked, answered already, or closed — takes one more
///    than the highest id before it, and `0` where none has one: an
///    answer no decision asked for.
///
/// So a decision and its response share one id, whatever came between
/// them, and `decision a, decision b, response b, response a,
/// response` — the last with no key — is `0, 1, 1, 0, 2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct UserStructuredDecisions {
    /// The log's id for the decision: see the rules above.
    pub id: u64,
    /// Who sent it, where the civilization knows: the sender of the message
    /// the chunk's key names. Absent for a key the civilization did not
    /// send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<Creator>,
    /// The decision, as the agent's program said it landed.
    #[serde(flatten)]
    pub chunk: UserStructuredDecisionsChunk,
}
