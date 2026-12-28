//! Which container: an agent or a tool.

use crate::store::{AgentId, ToolId};

/// One tool of the civilization's, by its row: what its run, its log, its
/// holds and its exposures are kept by, and at most one run per row: its
/// container.
pub type ToolKey = ToolId;

/// One container of the civilization's: an agent, by the record it is made
/// from; or a tool, by its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// An agent.
    Agent(AgentId),
    /// A tool.
    Tool(ToolKey),
}

