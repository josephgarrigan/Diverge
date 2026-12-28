//! Who lists and answers.

use crate::judge::{Container, Who};
use crate::store::{AccountId, AgentId, ToolId};

/// A party a request may be made of, as the civilization tells one from
/// another: who lists the requests made of it, and answers them. It is
/// the caller, whatever connection it is on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Party {
    /// An account, by its row.
    Account(AccountId),
    /// An agent, by its row.
    Agent(AgentId),
    /// A tool, by its row.
    Tool(ToolId),
}

impl Party {
    /// The party a caller is.
    pub fn of(who: &Who) -> Party {
        match who {
            Who::Account(id) => Party::Account(*id),
            Who::Container(declared) => match declared.container {
                Container::Agent(id) => Party::Agent(id),
                Container::Tool(id) => Party::Tool(id),
            },
        }
    }
}
