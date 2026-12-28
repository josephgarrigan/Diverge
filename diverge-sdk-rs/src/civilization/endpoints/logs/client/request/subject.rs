//! Whose log a request reads.

use serde::{Deserialize, Serialize};

use crate::civilization::endpoints::accounts;
use crate::civilization::reference;

/// Whose log: `type` naming the kind, and beside it the members of the
/// reference its family names it by — `{"type":"agent","name":"alice"}`,
/// `{"type":"tool","template":…,"owner":…}`,
/// `{"type":"account","issuer":…,"subject":…}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Subject {
    /// An agent's log: see [`agent_log`](crate::civilization::agent_log).
    Agent(reference::Agent),
    /// A tool's log: see [`tool_log`](crate::civilization::tool_log). Another
    /// civilization's tool, which an agent here lists, has one too — every
    /// call and read this civilization routed into it.
    Tool(reference::Tool),
    /// An account's command log, an administrator's among them: see
    /// [`command_log`](crate::civilization::command_log). Read under the
    /// accounts family's `logs` grant.
    Account(accounts::Reference),
}
