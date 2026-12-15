//! Why a container could not be started.

use std::fmt;

use diverge_sdk::daemon::endpoints::daemons::DaemonId;

use super::NoProvider;
use super::fuse::MountsError;
use crate::daemons;
use crate::logs;
use crate::store;

/// What a start fails with, in the order a start goes: the records,
/// the template, the provider — or, a remote tool, the daemon
/// record and the connection to it — the mounts, the run itself, the
/// log.
pub enum StartError {
    /// The records could not be read or written.
    Store(store::Error),
    /// The template the record names is not on record any more.
    NoTemplate(String),
    /// The tool is not on record any more: its row is gone,
    /// its agent is, or its agent's program no longer declares it.
    Gone,
    /// No provider to run on.
    Provider(NoProvider),
    /// The remote daemon's record a remote tool names, by ID, is not
    /// on record.
    NoDaemon(DaemonId),
    /// No connection to the daemon named could be opened.
    Daemon(daemons::Fail),
    /// A mount could not be served: a volume the provider refused, or
    /// a provider not connected.
    Mounts(String),
    /// The image's document, which says what a container of it needs,
    /// could not be gone by: there is none to read, or what it needs
    /// and what its template adds is more than a limit can say. Why,
    /// in a sentence.
    Document(String),
    /// A provider's capabilities exclude what the run or a mount
    /// needs, and it was not asked: what it lacks, in a sentence.
    Unsupported(String),
    /// An exposure of the tool's is not open, and a tool is started
    /// only with every one of its open: which, and why, in a sentence.
    Exposure(String),
    /// The provider did not run it, in its own words or the wire's.
    Run(String),
    /// A tool the agent is served could not be deployed: the name the
    /// agent is served it under, and why, in the tool's start's own
    /// words. An agent is up with every tool it is served up, or it
    /// is not up.
    Tool {
        /// The name the agent is served the tool under.
        name: String,
        /// Why it could not be deployed.
        reason: String,
    },
    /// The log could not be written.
    Logs(logs::Error),
    /// The start's own task ended without finishing it: it panicked,
    /// or the runtime is shutting down.
    Unfinished(String),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::Store(error) => write!(f, "{error}"),
            StartError::NoTemplate(id) => write!(f, "the template {id} is not on record"),
            StartError::Gone => f.write_str("the tool is not on record any more"),
            StartError::Provider(error) => write!(f, "{error}"),
            StartError::NoDaemon(id) => write!(f, "no remote daemon's record has the ID `{id}`"),
            StartError::Daemon(error) => write!(f, "{error}"),
            StartError::Mounts(error) => write!(f, "a mount could not be served: {error}"),
            StartError::Document(what) => write!(f, "{what}"),
            StartError::Unsupported(what) => write!(f, "a provider's capabilities exclude it: {what}"),
            StartError::Exposure(why) => write!(f, "the tool is not exposed: {why}"),
            StartError::Run(error) => write!(f, "the provider did not run the container: {error}"),
            StartError::Tool { name, reason } => write!(f, "the tool `{name}` the agent is served could not be deployed: {reason}"),
            StartError::Logs(error) => write!(f, "the log: {error}"),
            StartError::Unfinished(error) => write!(f, "the start did not finish: {error}"),
        }
    }
}

impl fmt::Debug for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl StartError {
    /// What a provider's capabilities lacked, where that is why the
    /// start failed: the sentence the daemon's `unsupported` error
    /// carries, in place of a failure.
    pub fn unsupported(&self) -> Option<&str> {
        match self {
            StartError::Unsupported(what) => Some(what),
            StartError::Provider(error) => error.unsupported(),
            _ => None,
        }
    }

    /// Why the run's image cannot be sourced, where that is why the
    /// start failed: the sentence the daemon's `no_source` error
    /// carries, in place of a failure.
    pub fn no_source(&self) -> Option<&str> {
        match self {
            StartError::Provider(error) => error.no_source(),
            _ => None,
        }
    }

    /// A run's mounts that could not be built, as the start's error.
    pub fn mounts(error: MountsError) -> StartError {
        match error {
            MountsError::Unsupported(what) => StartError::Unsupported(what),
            MountsError::Failed(what) => StartError::Mounts(what),
        }
    }
}

impl From<store::Error> for StartError {
    fn from(error: store::Error) -> Self {
        StartError::Store(error)
    }
}

impl From<logs::Error> for StartError {
    fn from(error: logs::Error) -> Self {
        StartError::Logs(error)
    }
}
