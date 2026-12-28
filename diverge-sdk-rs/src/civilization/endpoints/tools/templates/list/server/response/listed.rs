//! One template, as the civilization holds it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::listing::Keyed;
use crate::civilization::creator::Creator;
use crate::civilization::endpoints::tools::templates::Shown;

/// One template of the caller's: its id, when it was made, who made it,
/// its tags, and the template, with its arguments where the request
/// asked for them. The tags are the caller's and not
/// the template's: not in it, and not in its hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Listed {
    /// The id: the template's hash, as
    /// [`templates`](crate::civilization::endpoints::tools::templates) states
    /// it.
    pub id: String,
    /// When it was first made: by a create, or by the registration of
    /// the agent's program that first declared it. On the wire an RFC
    /// 3339 timestamp in UTC. A template made again — answered
    /// `Exists`, declared again, or made anew after a delete — keeps
    /// it, as it keeps its creator.
    pub created: DateTime<Utc>,
    /// Who made it: the client, over an endpoint; the agent or the
    /// tool of the client's that did so through the civilization; or the
    /// agent whose program first declared it at its registration.
    /// One [`Creator`](crate::civilization::creator::Creator), the direct
    /// maker; the maker's own maker is on the maker's list item. A
    /// template made again — answered `Exists`, declared again, or
    /// made anew after a
    /// delete — is the first maker's still.
    pub creator: Creator,
    /// Its tags, sorted bytewise: what
    /// [`tag`](crate::civilization::endpoints::tools::templates::tag) put on
    /// it and
    /// [`untag`](crate::civilization::endpoints::tools::templates::untag) has
    /// not taken off. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The template: every member of it, as it was handed in, and
    /// its `arguments` only where the request said
    /// `"arguments": true`. See
    /// [`Shown`]. With the arguments
    /// it is the bytes the id is the hash of; without them it is not.
    pub template: Shown,
}

/// Keyed by the id.
impl Keyed for Listed {
    type Key = String;

    fn key(&self) -> String {
        self.id.clone()
    }
}
