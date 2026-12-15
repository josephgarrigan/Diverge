//! One tool, as the daemon holds it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::daemon::expose::Exposure;
use crate::shared::listing::Keyed;
use crate::daemon::creator::Creator;
use crate::daemon::key;
use crate::shared::containers::info::{Mode, Scope};
use crate::shared::permission::Grant;
use super::{Attached, Run};
use crate::daemon::endpoints::tools::templates::Shown;

/// One tool: its template and its owner,
/// which together name it, when it was made, who made it, its tags,
/// the template, with its arguments where the request asked for
/// them, the agents that have it, and its run, if
/// its container is up. The tags are the tool's and not the
/// template's: not in it, and not in its hash.
///
/// # Another daemon's tool
///
/// A tool an agent's record lists from another daemon is listed here
/// as well, its owner that daemon. This daemon knows what its agents'
/// records say of it and what it routed into it, and nothing of what
/// it is made from: its `mode`, its `template`, its `run`, its
/// `permissions` and its `exposures` are absent, and it carries no
/// tags. Its `scope` is what the listing says: `instance` where the
/// listing names the agent that owns the tool there, `template` where
/// it names none. It is `deployed` while this daemon's connect to
/// it is open.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Listed {
    /// The template, by id: the lowercase hexadecimal SHA-256 of its
    /// canonical bytes, as
    /// [`tools`](crate::daemon::endpoints::tools)
    /// states it.
    pub id: String,
    /// Whose the tool is: the one agent, or nobody in particular, as
    /// its image's scope decides; or another daemon. See
    /// [`key::Owner`].
    pub owner: key::Owner,
    /// How the tool is kept running, as its image's `mode` says: lazy,
    /// run while anything holds it, or eager, held as well by any
    /// agent that has it. See
    /// [`Mode`]. Absent for another daemon's tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    /// How far the tool is shared, as its image's `scope` says: one
    /// per agent, or one for all. See [`Scope`]. Another daemon's tool
    /// has the scope its listing says: `instance` where the listing
    /// names its owning agent there, `template` where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    /// When the tool was made: by the first registration that declared
    /// the template under this owner, or the first edit that listed
    /// it. On the wire an RFC 3339 timestamp in UTC.
    pub created: DateTime<Utc>,
    /// Who made it: the agent whose registration first declared the
    /// template under this owner, or whoever's edit first listed it.
    /// One [`Creator`](crate::daemon::creator::Creator), the direct
    /// maker; the maker's own maker is on the maker's list item.
    pub creator: Creator,
    /// Its tags, sorted bytewise: what
    /// [`tag`](crate::daemon::endpoints::tools::tag) put on
    /// it and
    /// [`untag`](crate::daemon::endpoints::tools::untag) has
    /// not taken off. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The template: every member of it, as it was made,
    /// and its `arguments` only where the request said
    /// `"arguments": true`. See [`Shown`]. With the arguments it is
    /// the bytes the id is the hash of; without them it is not. Absent
    /// for another daemon's tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Shown>,
    /// The agents that have it now — every agent whose LAST
    /// registration declared the template under this owner, and every
    /// agent whose record lists it, in the order they first had it,
    /// each with how: see
    /// [`Attached`]. At most one for a tool an agent owns. Absent when
    /// empty: a tool nothing but a connect keeps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<Attached>,
    /// Whether it is active now: working, a call or a read the daemon
    /// routed into it in flight — what its log marks `active`.
    pub active: bool,
    /// When that last changed: the time its first call or read in
    /// flight began, if one is; the time its last ended, if not;
    /// absent for a tool never asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_active: Option<DateTime<Utc>>,
    /// Whether its container is up now.
    pub deployed: bool,
    /// When that last changed: the time its container came up, if it
    /// is up; the time it last went down, if not; absent for one never
    /// deployed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_deployed: Option<DateTime<Utc>>,
    /// Its run, while it is deployed: see [`Run`]. Absent while it
    /// does not run, and for another daemon's tool, which runs there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
    /// What its container declared it may ask of the daemon, at its
    /// registration when it last started: see [`Grant`]. Declared anew
    /// at every start, so it changes as the image does. Absent when
    /// empty — a tool whose container declared none, or has never
    /// started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<Grant>,
    /// What of it is reached at a public URL, as each of its
    /// template's exposures came to. See [`Exposure`]. Absent when
    /// empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exposures: Vec<Exposure>,
}

/// Keyed by the template's id and the owner, which together name the
/// tool.
impl Keyed for Listed {
    type Key = (String, key::Owner);

    fn key(&self) -> (String, key::Owner) {
        (self.id.clone(), self.owner.clone())
    }
}
