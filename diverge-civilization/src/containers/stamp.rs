//! What a running container is attested and recorded as, its agent's
//! name read as it is now.

use std::sync::Arc;

use diverge_sdk::civilization::creator::{self, Creator};
use diverge_sdk::civilization::key;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::mcp::attestation;
use sqlx::PgConnection;
use tokio::sync::watch;

use crate::civilization::Civilization;
use crate::store::agents::{self, Agent};
use crate::store::{self, AgentId};

/// One agent's name as it is now, for as long as anything running
/// says it. The rules:
///
/// 1. **One per agent**, in [`Live`](crate::civilization::Live), kept
///    while a stamp holds it and forgotten with the last: the agent's
///    own run's, and every run's of a tool it owns.
/// 2. **Taken under the name guard, with the row**: [`called`] reads
///    the agent's row and takes the cell under
///    [`reading`](super::Arrivals::reading), and a rename sets it
///    under [`renaming`](super::Arrivals::renaming), from before its
///    write to after its commit. So no start holds a name a rename has
///    changed, and no rename waits for a start.
/// 3. **Read at each use, never kept.** What is stamped or recorded
///    carries the name of the moment it was.
#[derive(Debug)]
pub struct Called(watch::Sender<Option<String>>);

impl Called {
    /// An agent of this name.
    pub fn new(name: Option<String>) -> Self {
        Called(watch::channel(name).0)
    }

    /// The name now.
    pub fn name(&self) -> Option<String> {
        self.0.borrow().clone()
    }

    /// The agent is named `name` from here on.
    pub fn set(&self, name: Option<String>) {
        self.0.send_replace(name);
    }
}

/// The agent's row, and its name's cell: rule 2 of [`Called`]. `None`
/// for an agent that is on record no more. `conn` is in hand already,
/// and nothing else is acquired under the guard.
pub async fn called(civilization: &Civilization, conn: &mut PgConnection, id: AgentId) -> Result<Option<(Agent, Arc<Called>)>, store::Error> {
    let _reading = civilization.live.arrivals.reading().await;
    let Some(agent) = agents::by_id(conn, id, false).await? else {
        return Ok(None);
    };
    let called = civilization.live.called(id, &agent.name).await;
    Ok(Some((agent, called)))
}

/// A running agent, as the civilization names it.
#[derive(Debug, Clone)]
pub struct AgentStamp {
    template: String,
    index: u64,
    called: Arc<Called>,
}

impl AgentStamp {
    /// The agent's, whose name is `called`'s.
    pub fn new(agent: &Agent, called: Arc<Called>) -> Self {
        AgentStamp { template: agent.template.clone(), index: agent.index, called }
    }

    /// The agent as a key, its name as it is now.
    pub fn key(&self) -> key::Agent {
        key::Agent { template: self.template.clone(), index: self.index, name: self.called.name() }
    }

    /// The agent as a sender and a maker, its name as it is now.
    pub fn sender(&self) -> Creator {
        Creator::Agent(creator::Agent { template: self.template.clone(), index: self.index, name: self.called.name() })
    }
}

/// A running agent as a caller of its tools: the agent, and the image
/// it was made from.
#[derive(Debug, Clone)]
pub struct CallerStamp {
    /// The agent.
    pub agent: AgentStamp,
    /// Its image.
    pub image: Image,
}

impl CallerStamp {
    /// The caller, as the civilization attests it under `_meta` on every call the
    /// agent sends outward and every chunk it says: its template, its
    /// index, its image, and its name as it is now.
    pub fn attestation(&self) -> attestation::Caller {
        attestation::Caller::Agent(attestation::Agent { image: self.image.clone(), key: self.agent.key() })
    }
}

/// A running tool, as the civilization names it: its image, its
/// template, and the agent that owns it where one does.
#[derive(Debug, Clone)]
pub struct ToolStamp {
    /// Its image.
    pub image: Image,
    /// Its template.
    pub template: String,
    /// The agent whose own it is; `None` for one that is no agent's in
    /// particular.
    pub owner: Option<AgentStamp>,
}

impl ToolStamp {
    /// Whose it is, its owner's name as it is now.
    pub fn owner(&self) -> key::Owner {
        match &self.owner {
            Some(agent) => key::Owner::Agent(agent.key()),
            None => key::Owner::Template,
        }
    }

    /// The tool as the civilization attests it under `_meta`, on
    /// everything its server answers.
    pub fn attestation(&self) -> attestation::Tool {
        attestation::Tool { image: self.image.clone(), template: self.template.clone(), owner: self.owner() }
    }

    /// The tool as a sender and a maker.
    pub fn sender(&self) -> Creator {
        Creator::Tool(creator::Tool { template: self.template.clone(), owner: self.owner() })
    }
}

/// A running container of either kind.
#[derive(Debug, Clone)]
pub enum Stamp {
    /// An agent's.
    Agent(CallerStamp),
    /// A tool's.
    Tool(ToolStamp),
}

impl Stamp {
    /// The container as a sender and a maker, now.
    pub fn sender(&self) -> Creator {
        match self {
            Stamp::Agent(stamp) => stamp.agent.sender(),
            Stamp::Tool(stamp) => stamp.sender(),
        }
    }

    /// The caller the container is of its tools: an agent's, and none
    /// for a tool's, which is served none.
    pub fn caller(&self) -> Option<&CallerStamp> {
        match self {
            Stamp::Agent(stamp) => Some(stamp),
            Stamp::Tool(_) => None,
        }
    }
}
