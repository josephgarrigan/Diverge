//! Which container: an agent or a tool.

use diverge_sdk::daemon::creator::{self, Creator};

use crate::store::agents::Agent;
use crate::store::tools::Tool;
use crate::store::{AgentId, ToolId};

/// One tool of the daemon's, by its row: what its run, its log, its
/// holds and its exposures are kept by. A tool this daemon runs and
/// one another daemon runs alike — the row says which — and at most
/// one run per row: a container, or the connect this daemon holds on
/// the other daemon's tool.
pub type ToolKey = ToolId;

/// A connect scope's number among those opened on the daemon's tools
/// since the daemon started: minted by [`Live`](crate::daemon::Live),
/// never given twice. What holds a tool's run up for the scope's
/// life — a real connection, beside the real use that is an exchange
/// in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConnectionId(pub u64);

/// One container of the daemon's: an agent, by the record it is made
/// from; or a tool, by its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// An agent.
    Agent(AgentId),
    /// A tool.
    Tool(ToolKey),
}

/// What an agent is as a maker and as a sender: its template, index
/// and name, which is what its log items and its messages carry.
pub fn sender_of_agent(agent: &Agent) -> Creator {
    Creator::Agent(agent.snapshot())
}

/// The tool as a maker and as a sender: its template and whose it is,
/// `owner` being its owning agent's row where it has one. `None` for
/// an agent's tool whose agent was not given.
pub fn sender_of_tool(tool: &Tool, owner: Option<&Agent>) -> Option<Creator> {
    Some(Creator::Tool(creator::Tool {
        template: tool.template.clone(),
        owner: tool.owner(owner)?,
    }))
}
