//! A container as it is served: what it is named as, and which it is.

use crate::containers::{Key, Stamp};
use crate::store::{AgentId, ToolId};

/// Which container a run is, by its row: the two kinds whose program
/// may open a `/civilization` connection and put requests to the
/// civilization. It says whose template's authorizer answers for them,
/// and whose log keeps them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// An agent's container.
    Agent(AgentId),
    /// A tool's container.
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

/// A running container, as its `/civilization` connections are served.
#[derive(Debug, Clone)]
pub struct Running {
    /// What its requests make things as: the container itself, a
    /// `Creator::Agent` or a `Creator::Tool`, its agent's name read at
    /// each use.
    pub stamp: Stamp,
    /// The container, by its row.
    pub container: Container,
}
