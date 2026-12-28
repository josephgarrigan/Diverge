//! One remote civilization, as this civilization records it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::CivilizationId;
use crate::civilization::creator::Creator;
use crate::shared::Identity;
use crate::shared::listing::Keyed;

/// One remote civilization this civilization reaches: a record of one account of
/// ours there. The rules:
///
/// 1. **The ID** is how a relay names it: the hash
///    of `civilization` and `identity` — see [`CivilizationId::of`] — so
///    neither ever changes. The description, the address and the
///    tags do.
/// 2. **The remote** is `civilization`, the identity the remote civilization answers
///    a handshake as. Several records may name the same remote: each is
///    another account of ours there.
/// 3. **Ours** is `identity`, the identity this civilization presents to it,
///    one of the host's, from whatever issuer: it need not be the
///    remote's.
/// 4. **Reached** by dialling `address`, over a pool of connections
///    the civilization keeps to it: see the rules of [`civilizations`](super).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Civilization {
    /// The ID: what it reaches and as whom, hashed. Unique among the
    /// records.
    pub id: CivilizationId,
    /// What it is, in the caller's words; empty where none was given.
    pub description: String,
    /// The remote civilization, by the identity it answers as.
    pub civilization: Identity,
    /// The identity this civilization presents to it: our account there.
    pub identity: Identity,
    /// Where it is dialled: `host:port`, or a URL with a scheme of its
    /// own, as the caller wrote it. Empty where none was given: the
    /// remote is not reached until one is.
    pub address: String,
    /// The tags on it, sorted.
    pub tags: Vec<String>,
    /// When it was added.
    pub created: DateTime<Utc>,
    /// Who added it.
    pub creator: Creator,
    /// How many connections this civilization has open to it now: those it
    /// keeps, whether or not anything uses them, and `0` while the
    /// remote is not reached or the record has no address.
    pub connections: u64,
}

/// Keyed by the ID.
impl Keyed for Civilization {
    type Key = CivilizationId;

    fn key(&self) -> CivilizationId {
        self.id
    }
}
