//! The document itself.

use diverge_sdk::civilization::DEFAULT_PORT;
use diverge_sdk::shared::Identity;
use serde::{Deserialize, Serialize};

use super::{Connections, Postgres};

/// The whole of `civilization.yaml`: what the civilization is told.
///
/// An absent file is this type's [`Default`]. An unknown key is an
/// error, so a misspelled setting is refused rather than ignored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// The TCP port the civilization accepts the protocol on: a WebSocket
    /// upgrade at any path, on every interface. Absent means
    /// [`DEFAULT_PORT`], one above the port a provider listens on, so
    /// that a civilization and a provider on one host do not contend for it.
    pub port: u16,
    /// Who the civilization is: the one identity whose token it presents on
    /// every connection it accepts — to a client, a provider and
    /// another civilization alike, whatever issuer theirs is from — and to
    /// every provider it dials. It is one of the civilization's
    /// identities — of its database, or of the root's where
    /// `filesystem_identities` is set — read at each connection, and so
    /// signed in at any time.
    /// It lists no issuer the civilization trusts: whom the civilization admits is
    /// its accounts' and its providers' records'
    /// to say, from whatever issuer each is. Absent, the civilization has no
    /// identity, and completes no handshake.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<Identity>,
    /// Whether the civilization uses the root's
    /// [`identities`](diverge_sdk::identities), the files every program on
    /// the host shares, besides those its database keeps. An identity in
    /// both is the database's. Unset, no file of them is read or listed.
    /// Absent means true.
    pub filesystem_identities: bool,
    /// The identities that are administrators: each an account, made at
    /// the start where it is none, everything it asks authorized. What
    /// makes a fresh civilization, which has no other account, reachable at
    /// all. Read at the start: one no longer named is an administrator
    /// no more, and stays an account. Absent, none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub admins: Vec<Identity>,
    /// The database the civilization keeps its records in and serves to its
    /// containers: see [`Postgres`]. Read at start and never changed
    /// while the civilization runs: another database is another start.
    /// Absent means local, with its defaults.
    pub postgres: Postgres,
    /// How many seconds a container — an agent or a tool — may go
    /// unused before the civilization ends its run. The clock resets on
    /// every use and does not run while the container is active; the
    /// record stays, and the next use starts the container again.
    /// Absent means ten.
    pub idle_seconds: u64,
    /// How many connections the civilization keeps to one peer, and how
    /// much one of them carries before it counts as full: see
    /// [`Connections`]. Absent means its defaults.
    pub connections: Connections,
}

/// What a civilization runs on before it has written a line of
/// configuration: the port one above the provider's, no identity, the
/// root's identities used, no administrator, a Postgres of its own, ten seconds of idleness, and
/// the connections' defaults.
impl Default for Config {
    fn default() -> Self {
        Config {
            port: DEFAULT_PORT,
            identity: None,
            filesystem_identities: true,
            admins: Vec::new(),
            postgres: Postgres::default(),
            idle_seconds: 10,
            connections: Connections::default(),
        }
    }
}
