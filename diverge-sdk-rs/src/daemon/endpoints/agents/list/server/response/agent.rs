//! One agent, as the daemon holds it.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::listing::Keyed;
use crate::daemon::creator::Creator;
use crate::daemon::endpoints::agents::edit::client::request::Listing;
use crate::daemon::agent_log::Provider;
use crate::shared::permission::Grant;

/// One agent of the caller's: what the daemon knows of it without
/// reading its log.
///
/// Everything here the daemon holds for the agent's life, so a list
/// costs no more than the agents it names. What an agent has SAID is
/// its [`logs`](crate::daemon::endpoints::logs), read
/// separately; what it was made from is its template's, named by id,
/// and the mounts it added are its create's and its edits', and
/// neither is repeated here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Agent {
    /// The name, as its create gave it, if it gave one; absent for an
    /// agent made with none, which is reached by its template and its
    /// index alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The template it was made from, by id: the hash a
    /// [`templates::create`](crate::daemon::endpoints::agents::templates::create)
    /// answered, and what a
    /// [`templates::list`](crate::daemon::endpoints::agents::templates::list)
    /// names it by.
    pub template: String,
    /// Its number among all agents the daemon ever made from
    /// that template, deleted ones included: the first made is `1`,
    /// each after is one more, and no number is given twice. The
    /// template and the index together name the agent once and for
    /// all, where a name is free again once the agent is deleted.
    pub index: u64,
    /// Who made it: the client, over an endpoint, or the agent or the
    /// tool of the client's that did so through the daemon.
    /// One [`Creator`](crate::daemon::creator::Creator), the direct
    /// maker; the maker's own maker is on the maker's list item.
    pub creator: Creator,
    /// When the create made it.
    pub created: DateTime<Utc>,
    /// Whether the agent is active now: working, a loop running in it.
    /// Whether its container is up is [`deployed`](Self::deployed).
    pub active: bool,
    /// When that last changed: the time its loop began, if one runs;
    /// the time its last loop ended, if not; absent for an agent that
    /// has never run a loop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_active: Option<DateTime<Utc>>,
    /// Whether its container is up now.
    pub deployed: bool,
    /// When that last changed: the time its container came up, if it
    /// is up; the time it last went down, if not; absent for one never
    /// deployed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_deployed: Option<DateTime<Utc>>,
    /// The provider it is deployed on, or was last; absent for an
    /// agent never deployed. See [`Provider`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provider>,
    /// The `logs_index` of its latest log item: how long its log is,
    /// and where a read that wants only what comes next starts.
    /// `0` for an empty log.
    pub logs_index: u64,
    /// The tools its record lists, each keyed by the id of its tool
    /// template, its value where it runs — `{}` for a tool of this
    /// daemon, or another daemon: what an
    /// [`edit`](crate::daemon::endpoints::agents::edit) gave it, as it
    /// stands. See [`Listing`]. Absent when empty. The
    /// [`tools`](crate::daemon::endpoints::tools) list reports the same
    /// from the other side.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tools: BTreeMap<String, Listing>,
    /// The tool templates its LAST registration declared, by
    /// id, in the order it first declared them, each once: the tools
    /// it has as dependencies now, as
    /// [`tools`](crate::daemon::endpoints::tools)
    /// lists them from the other side. A registration
    /// replaces them whole. A template here may be among `tools` as
    /// well: the agent has that tool once. Absent when empty — an
    /// agent that never
    /// registered, or declared nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
    /// What its container declared it may ask of the daemon, at its
    /// registration when it last started: see [`Grant`]. Declared anew
    /// at every start, so it changes as the image does. Absent when
    /// empty — an agent whose container declared none, or has never
    /// started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<Grant>,
    /// Its tags, sorted bytewise: what
    /// [`tag`](crate::daemon::endpoints::agents::tag) put on it and
    /// [`untag`](crate::daemon::endpoints::agents::untag) has not taken
    /// off. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Keyed by the template and the index, which together name the
/// agent once and for all; the name is not in it.
impl Keyed for Agent {
    type Key = (String, u64);

    fn key(&self) -> (String, u64) {
        (self.template.clone(), self.index)
    }
}
