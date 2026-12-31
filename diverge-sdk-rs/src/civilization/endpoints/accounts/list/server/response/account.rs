//! One account, as the civilization holds it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::authorizer::Authorizer;
use crate::civilization::creator::Creator;
use crate::shared::Identity;
use crate::shared::listing::Keyed;

/// One account: its identity, what it is for, its authorizer,
/// whether a client is connected as it now, its tags, when it was
/// created and by whom, and whether the civilization's configuration names it
/// an administrator. A list sends them oldest created first.
///
/// An administrator is an account like any other, but that every request
/// of its is authorized, whatever its authorizer, and it is not deleted. The
/// civilization settles which accounts are administrators at its start, from
/// its configuration: an identity named there with no account is given
/// one, its authorizer `"none"`, and an account no longer named is an
/// administrator no more, and otherwise as it was: what its own
/// authorizer allows is all it may do.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Account {
    /// The identity the account is: the `(issuer, subject)` a client's
    /// token establishes.
    pub identity: Identity,
    /// What the account is for, as its create or edit said. Absent,
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What authorizes every request it puts to the civilization: see
    /// [`authorizer`](crate::civilization::authorizer). Of an administrator,
    /// what will once it is one no more.
    pub authorizer: Authorizer,
    /// Whether a client is connected as it now.
    pub connected: bool,
    /// When that last changed: the time the first connection now up
    /// was made, if one is; the time the last one ended, if not;
    /// absent for an account never connected as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_connected: Option<DateTime<Utc>>,
    /// Its tags, sorted bytewise: what
    /// [`tag`](crate::civilization::endpoints::accounts::tag) put on it and
    /// [`untag`](crate::civilization::endpoints::accounts::untag) has not
    /// taken off. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// When it was made. On the wire an RFC 3339 timestamp in
    /// UTC.
    pub created: DateTime<Utc>,
    /// Who created it: the client, over an endpoint, or the agent or
    /// the tool of the client's that did so through the civilization. One
    /// [`Creator`](crate::civilization::creator::Creator), the direct maker.
    /// Absent for one the civilization made itself, for an administrator its
    /// configuration names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator: Option<Creator>,
    /// Whether the civilization's configuration names the identity an
    /// administrator, whose every request is authorized. Absent, `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub admin: bool,
}

/// Keyed by the identity, which does not change while it is listed.
impl Keyed for Account {
    type Key = Identity;

    fn key(&self) -> Identity {
        self.identity.clone()
    }
}
