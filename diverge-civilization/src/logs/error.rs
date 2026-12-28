//! Why a log could not be read or written.

use std::fmt;

use crate::store;

/// What a log fails with: the database, or an item that would not
/// serialize or parse.
#[derive(Debug)]
pub enum Error {
    /// The database refused, or could not be reached.
    Store(store::Error),
    /// An item would not serialize, or one kept would not parse.
    Json(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Store(error) => write!(f, "{error}"),
            Error::Json(error) => write!(f, "a log item did not serialize or parse: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Store(error) => Some(error),
            Error::Json(error) => Some(error),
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
