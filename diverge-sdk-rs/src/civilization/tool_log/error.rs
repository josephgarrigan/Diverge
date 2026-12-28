//! An error the civilization met keeping a tool, as the tool's log keeps it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared;

/// An error of the civilization's own, met keeping the tool — kept under its own member so nothing in it is mistaken for
/// the item's `type`.
///
/// The same error kept again with nothing between is counted on this
/// one, as an agent's log counts it: see
/// [Repeats](crate::civilization::agent_log::Error#repeats).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Error {
    /// The error, whole.
    pub error: shared::error::Error,
    /// How many times in a row the log kept it: `1` for once.
    pub count: u64,
    /// When the log kept it last: an RFC 3339 timestamp in UTC, as
    /// `created` is.
    pub latest: DateTime<Utc>,
}
