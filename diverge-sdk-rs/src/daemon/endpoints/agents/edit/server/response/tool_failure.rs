//! One tool an edit did not add, or did not take.

use serde::{Deserialize, Serialize};

use crate::shared::error::Error;

/// One change to an agent's `tools` that was not made: the template
/// the entry is keyed by, and why. Every other change the edit asked
/// was made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AgentsEditToolFailure")]
pub struct ToolFailure {
    /// The tool template, by id: the key of the entry the patch added,
    /// replaced or took.
    pub template: String,
    /// Why the entry is as it was: see [`ToolRefusal`].
    pub reason: ToolRefusal,
}

/// Why one change to an agent's `tools` was not made. Snake case on
/// the wire, a bare word or `{"error":…}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AgentsEditToolRefusal")]
#[serde(rename_all = "snake_case")]
pub enum ToolRefusal {
    /// The entry was to be taken, and the agent has a tool call or a
    /// resource read into that tool unanswered: its own program's, or
    /// one made as it on a connect. The tool is the agent's still.
    Active,
    /// No grant the caller holds allows the change over this template
    /// and this agent together.
    Forbidden,
    /// The entry was to be added, and its key is no tool template the
    /// daemon has; or, for another daemon's tool, the daemon named is
    /// no record of this one's.
    NotFound,
    /// The change could not be made: a tool the daemon could not make
    /// or could not deploy, in the daemon's own words. Nothing of this
    /// entry was kept.
    Error(Error),
}
