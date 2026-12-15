//! Whose a tool is: one agent's, nobody's, or another daemon's.

use serde::{Deserialize, Serialize};

use super::Agent;
use crate::daemon::reference::Remote;

/// Whose a tool is, as the daemon answers it: the one agent it is for,
/// once and for all, where its image's `scope` is `instance`; nobody
/// in particular, where it is `template`; or another daemon, for a
/// tool that daemon runs — as the request that listed it named it,
/// since what names an agent on another daemon is that daemon's to
/// say. Externally tagged on the wire, snake case:
/// `{"agent":{"template":…,"index":…}}`, the string `"template"`, or
/// `{"daemon":{"daemon":…}}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The one agent, once and for all: a tool's whose template's
    /// image's `scope` is `instance`.
    Agent(Agent),
    /// Nobody in particular: a tool's whose template's image's `scope`
    /// is `template`.
    Template,
    /// Another daemon: see [`Remote`].
    Daemon(Remote),
}
