//! Why the civilization's state could not be made whole.

use std::fmt;

use crate::logs;
use crate::store;

/// What [`run`](super::run) fails with: the store, a log, or a log's
/// own `deployed`.
#[derive(Debug)]
pub enum Error {
    /// The store refused.
    Store(store::Error),
    /// A log could not be read or appended to.
    Logs(logs::Error),
    /// A log's latest `deployed` names no provider that can be read,
    /// so its `undeployed` cannot be written.
    Deployed {
        /// What the log's owner is: an agent, or a tool.
        owner_type: &'static str,
        /// Its row.
        owner: i64,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Store(error) => write!(f, "{error}"),
            Error::Logs(error) => write!(f, "{error}"),
            Error::Deployed { owner_type, owner } => write!(f, "the log of the {owner_type} {owner}: its latest `deployed` names no provider"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Store(error) => Some(error),
            Error::Logs(error) => Some(error),
            Error::Deployed { .. } => None,
        }
    }
}

impl From<store::Error> for Error {
    fn from(error: store::Error) -> Self {
        Error::Store(error)
    }
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        Error::Store(store::Error::from(error))
    }
}

impl From<logs::Error> for Error {
    fn from(error: logs::Error) -> Self {
        Error::Logs(error)
    }
}
