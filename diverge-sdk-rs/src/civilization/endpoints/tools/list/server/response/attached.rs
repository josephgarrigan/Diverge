//! One agent that has a tool.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::key;

/// One agent that has the tool, and how: its last registration
/// declared the tool's template, its record lists it, or both. A tool
/// an agent owns has at most one, its owner; a tool that is nobody's
/// in particular every agent that has it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Attached {
    /// The agent, by its [`key`](crate::civilization::key): its template and
    /// its index, with its name beside when it has one.
    pub agent: key::Agent,
    /// When the agent's registration last declared the template. On
    /// the wire an RFC 3339 timestamp in UTC. Every registration that
    /// declares it moves this forward; one that leaves it out takes
    /// it away. Absent where the agent's program does not declare the
    /// tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared: Option<DateTime<Utc>>,
    /// Whether the agent's record lists the template, in its `tools`.
    /// An agent here has the tool one way at least: declared, listed,
    /// or both.
    pub listed: bool,
}
