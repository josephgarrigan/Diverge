//! One agent, as the store holds it.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diverge_sdk::daemon::creator::{self, Creator};
use diverge_sdk::daemon::endpoints::agents::create::client::request::{FuseMount, VolumeMount};
use diverge_sdk::daemon::endpoints::agents::edit::client::request::Listing;
use diverge_sdk::daemon::endpoints::agents::list::server::response;
use diverge_sdk::daemon::agent_log::{self as logs, Identity};
use diverge_sdk::daemon::key;
use diverge_sdk::shared::permission::Grant;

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
    /// Its own provider, where its template names none and it names
    /// one. What is in effect is
    /// [`Effective`](crate::containers::effective::Effective).
    pub provider: Option<Identity>,
    /// Its own volume mounts, on the provider in effect, beside its
    /// template's.
    pub volume_mounts: Vec<VolumeMount>,
    /// Its own files of providers' volumes, served across the daemon,
    /// beside its template's.
    pub fuse_file_mounts: Vec<FuseMount>,
    /// Its own directories of providers' volumes, likewise.
    pub fuse_directory_mounts: Vec<FuseMount>,
    /// What its container declared it may ask of the daemon, at its
    /// registration when it last started; empty for one that declared
    /// none, or has never started.
    pub permissions: Vec<Grant>,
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
    /// The tool templates its last registration declared, by
    /// id, each once, in the order first declared: read with the row
    /// from its holds, never stored on it.
    pub dependencies: Vec<String>,
    /// The tools its record lists, each by its template's id, and
    /// where it is: read with the row from its holds, likewise.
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
    /// now, whether its container is up, and how long its log is.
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
            dependencies: self.dependencies.clone(),
            permissions: self.permissions.clone(),
            tags: self.tags.clone(),
        }
    }
}
