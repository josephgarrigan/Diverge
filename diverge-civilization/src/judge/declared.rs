//! A container as it is served: the grants its program declared, and
//! which container it is, whose attachments `attached` reaches.

use std::sync::Arc;

use diverge_sdk::civilization::grant::{self, Converted, Grant};

use crate::containers::{Key, Stamp};
use crate::store::{AgentId, ToolId};

/// What a container's program declared at its registration, fixed for
/// the run: what its requests make things as, the civilization's
/// grants its declaration converts to, and the actions it holds within
/// `attached`, kind by kind, which no civilization grant can say and which
/// are judged against what is attached to the container.
#[derive(Debug, Clone)]
pub struct Fixed {
    /// What the container's requests make things as: the container
    /// itself, a `Creator::Tool` or a `Creator::Agent`, read for each.
    pub stamp: Stamp,
    /// Every grant a role could hold, in no order.
    pub grants: Vec<Grant>,
    /// The actions held within `attached`, kind by kind, in no order.
    pub attached: grant::Attached,
    /// The actions it holds within `self`, kind by kind.
    pub own: grant::Own,
    /// The attach grants one of whose reaches is `attached` or `self`:
    /// see [`grant::Attaching`].
    pub attaching: Vec<grant::Attaching>,
}

impl Fixed {
    /// From a container's declared permissions, converted.
    pub fn new(stamp: Stamp, converted: Converted) -> Fixed {
        Fixed {
            stamp,
            grants: converted.grants,
            attached: converted.attached,
            own: converted.own,
            attaching: converted.attaching,
        }
    }
}

/// Which container a run is, by its row: the two kinds whose program
/// may open a `/civilization` connection and put requests to the civilization.
/// What tells them apart is what `attached` reaches — see
/// [`Standing`](super::Standing) — and whose log keeps its commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// An agent's container: attached to the tools it is served.
    Agent(AgentId),
    /// A tool's container: attached to the agents that have it.
    Tool(ToolId),
}

impl Container {
    /// The container's run's key.
    pub fn key(self) -> Key {
        match self {
            Container::Agent(id) => Key::Agent(id),
            Container::Tool(tool) => Key::Tool(tool),
        }
    }
}

/// A container, as its `/civilization` connections are served: what its
/// program declared, and which container it is, whose attachments —
/// read fresh for every request — are what `attached` reaches.
#[derive(Debug, Clone)]
pub struct Declared {
    /// What the container's program declared.
    pub fixed: Arc<Fixed>,
    /// The container, by its row: whose attachments `attached`
    /// reaches.
    pub container: Container,
}
