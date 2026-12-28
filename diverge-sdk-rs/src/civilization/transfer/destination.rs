//! The two places a transfer lands.

use serde::{Deserialize, Serialize};

use crate::civilization::reference;

/// Where a transfer puts what it copies: at a path in an agent's
/// container, or at a path in a tool's. Untagged JSON, told apart by its members
/// — `{"agent":…,"path":…}`, `{"tool":…,"path":…}` — and an
/// object with members of both does not decode.
///
/// # What lands where
///
/// A file source lands at `path`, replaced whole, as a
/// [`write`](crate::shared::containers::write_path) replaces it. A
/// directory source lands as `path`: each file of it at `path` joined
/// with the file's path within the source, every parent made, and
/// nothing already at the destination removed — a file there that the
/// source has no file for stays. An agent or a tool
/// that is not running is started for the transfer, and held up until
/// it finishes. Another civilization's
/// tool is no destination: its container is that civilization's, and naming
/// one is the transfer's `NoDestination`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Destination {
    /// A path in an agent's container.
    Agent {
        /// The agent: see [`reference::Agent`].
        agent: reference::Agent,
        /// The destination, as components from the container's root; at
        /// least one, each a name.
        path: Vec<String>,
    },
    /// A path in a tool's container.
    Tool {
        /// The tool: see [`reference::Tool`].
        tool: reference::Tool,
        /// The destination, as components from the container's root; at
        /// least one, each a name.
        path: Vec<String>,
    },
}
