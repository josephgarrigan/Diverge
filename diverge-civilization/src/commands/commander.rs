//! Whose book a request is kept in.

use crate::containers::ToolKey;
use crate::judge::{Container, Who};
use crate::store::{AccountId, AgentId};

/// Who put a request to the civilization, as its book is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Commander {
    /// An account, by its row.
    Account(AccountId),
    /// A tool's container: its commands go into the tool's own log.
    Tool(ToolKey),
    /// An agent's container: its commands go into the agent's own log.
    Agent(AgentId),
}

impl Commander {
    /// The requester `who` is.
    pub fn of(who: &Who) -> Commander {
        match who {
            Who::Account(id) => Commander::Account(*id),
            Who::Container(declared) => match declared.container {
                Container::Tool(tool) => Commander::Tool(tool),
                Container::Agent(agent) => Commander::Agent(agent),
            },
        }
    }
}
