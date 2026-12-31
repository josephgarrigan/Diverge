//! One agent, as the store holds it.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::{self, Creator};
use diverge_sdk::civilization::endpoints::agents::list::server::response::Listing;
use diverge_sdk::civilization::endpoints::agents::list::server::response;
use diverge_sdk::civilization::agent_log::{self as logs, Identity};
use diverge_sdk::civilization::key;

use crate::store::AgentId;

/// An agent row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    /// The row.
    pub id: AgentId,
    /// The template it was made from, by id.
    pub template: String,
    /// Its index among agents made from that template.
    pub index: u64,
    /// The name, if the agent has one.
    pub name: Option<String>,
    /// The provider it last ran on, if it ever ran.
    pub last_provider: Option<Identity>,
    /// When its container last came up or went down.
    pub last_deployed: Option<DateTime<Utc>>,
    /// When its loop last began or ended.
    pub last_active: Option<DateTime<Utc>>,
    /// Its tags, sorted bytewise.
    pub tags: Vec<String>,
    /// When it was made.
    pub created: DateTime<Utc>,
    /// Who made it.
    pub creator: Creator,
    /// The tool templates its own template lists, by id, in that order:
    /// the tools it has for as long as it is. Read with the row from the
    /// template's, never stored on it.
    pub given: Vec<String>,
    /// The tools attached to it, each by its template's id: every one it
    /// has but those `given`. Read with the row from its holds, likewise.
    pub tools: BTreeMap<String, Listing>,
}

impl Agent {
    /// The agent as a key: its template, its index, and its name as
    /// it is called now.
    pub fn key(&self) -> key::Agent {
        key::Agent {
            template: self.template.clone(),
            index: self.index,
            name: self.name.clone(),
        }
    }

    /// The agent as a creator: the same three.
    pub fn snapshot(&self) -> creator::Agent {
        creator::Agent {
            template: self.template.clone(),
            index: self.index,
            name: self.name.clone(),
        }
    }

    /// The agent as a list reports it, given whether a loop runs in it
    /// now, whether its container is up, and its log's last number.
    pub fn report(&self, active: bool, deployed: bool, logs_index: u64) -> response::Agent {
        response::Agent {
            name: self.name.clone(),
            template: self.template.clone(),
            index: self.index,
            creator: self.creator.clone(),
            created: self.created,
            active,
            last_active: self.last_active,
            deployed,
            last_deployed: self.last_deployed,
            provider: self.last_provider.clone().map(|identity| logs::Provider { identity }),
            logs_index,
            tools: self.tools.clone(),
            tags: self.tags.clone(),
        }
    }
}
