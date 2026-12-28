//! One provider, as the civilization holds it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::civilization::endpoints::providers::{Direction, Status};
use crate::provider::endpoints::capacity;
use crate::shared::Identity;
use crate::shared::listing::Keyed;

/// One provider the civilization keeps a record of: its identity, the
/// direction its connection is made in — its members beside the
/// record's own, under `direction` — whether it is enabled, what it is in the
/// caller's words and its tags, who made the record and when, and
/// where the civilization stands with it now — and, connected, what the
/// provider answered its `info` and `capacity` asks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Provider {
    /// The provider's identity: the `(issuer, subject)` its token
    /// establishes in the handshake.
    pub identity: Identity,
    /// How the connection is made: see [`Direction`].
    #[serde(flatten)]
    pub direction: Direction,
    /// Whether the civilization works with it: dials it, or admits it.
    pub enabled: bool,
    /// What it is, in the caller's words — the operator's note, which
    /// the provider never sees; empty where none was given.
    pub description: String,
    /// The tags on it, sorted.
    pub tags: Vec<String>,
    /// When the record was made.
    pub created: DateTime<Utc>,
    /// Who made it.
    pub creator: Creator,
    /// Where the civilization stands with it now: see [`Status`].
    pub status: Status,
    /// The provider's latest answer to the civilization's `capacity` ask, as
    /// the civilization cached it: see
    /// [`Frame`](crate::provider::endpoints::capacity::server::response::Frame).
    /// Absent until the provider has answered once, and whenever the
    /// status is not `connected`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<capacity::server::response::Frame>,
}

/// Keyed by the identity.
impl Keyed for Provider {
    type Key = Identity;

    fn key(&self) -> Identity {
        self.identity.clone()
    }
}
