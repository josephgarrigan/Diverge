//! The civilization's pieces, built once.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::Live;
use crate::config::Connections;
use crate::database::Target;
use crate::judge::CivilizationAuthenticator;
use crate::logs::Logs;
use crate::providers::ProviderBook;
use crate::store::Store;

/// The civilization: its records and its logs, and what is live.
/// Built once at start and shared behind an `Arc` by every connection
/// and every scope.
#[derive(Debug)]
pub struct Civilization {
    /// The records and the logs.
    pub store: Store,
    /// What every log is written through.
    pub logs: Logs,
    /// The civilization's side of every handshake: its own tokens, and whom
    /// it admits.
    pub authenticator: Arc<CivilizationAuthenticator>,
    /// The providers it works with: their records, as they stand.
    pub providers: Arc<ProviderBook>,
    /// What is nobody's record.
    pub live: Live,
    /// What is exposed at a public URL now: see
    /// [`exposures`](crate::exposures).
    pub exposures: crate::exposures::Exposures,
    /// How long a container may go unused before its run is ended:
    /// `idle_seconds` of the configuration.
    pub idle: Duration,
    /// What every pool of connections is held to: `connections` of
    /// the configuration. See [`pool`](crate::pool).
    pub connections: Connections,
    /// The database the civilization serves, as the civilization reaches it: see
    /// [`database`](crate::database).
    pub database: Target,
    /// The civilization's stop: sent `true` by a loopback `POST /stop` (see
    /// [`stop`](crate::serve::stop)), or by the signal, and read by
    /// the listener, which drains on it. Made by [`run`](crate::serve::run)
    /// and held here so a handler can reach it.
    pub stop: watch::Sender<bool>,
}

impl Civilization {
    /// A civilization on an open store, admitting by `authenticator`,
    /// working with the providers whose records `providers` holds,
    /// ending a run unused for `idle`, keeping its pools of connections to `connections`, serving the database
    /// `database`, stopped through `stop`, with nothing live yet.
    pub fn new(store: Store, authenticator: Arc<CivilizationAuthenticator>, providers: Arc<ProviderBook>, idle: Duration, connections: Connections, database: Target, stop: watch::Sender<bool>) -> Self {
        Civilization {
            logs: Logs::new(store.clone()),
            store,
            authenticator,
            providers,
            live: Live::new(),
            exposures: crate::exposures::Exposures::default(),
            idle,
            connections,
            database,
            stop,
        }
    }
}
