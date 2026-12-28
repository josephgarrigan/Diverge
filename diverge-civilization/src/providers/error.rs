//! Why a provider's connection did not come to be used.

use std::fmt;

use diverge_sdk::provider::endpoints::generation::Generation;
use diverge_sdk::provider::endpoints::generation::client::execute::ExecuteError as GenerationError;
use diverge_sdk::provider::endpoints::info::client::execute::ExecuteError as InfoError;

/// What [`prepare`](super::prepare) fails with: one of the things
/// asked of a provider before a connection to it is used.
#[derive(Debug)]
pub enum Error {
    /// The socket ended before the provider had answered.
    Ended,
    /// The provider holds connections of this civilization's in a greater
    /// generation than the one stated, which this is: it ends the
    /// connection, and the next states a greater.
    Stale(Generation),
    /// The provider did not take the generation: it did not answer,
    /// or answered something that is not an answer to it.
    Generation(GenerationError),
    /// The provider did not answer its info, or answered something
    /// that is not one: the socket is not a provider's.
    Info(InfoError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Ended => f.write_str("the connection ended before the provider answered"),
            Error::Stale(generation) => write!(f, "the provider holds connections of this civilization's of a newer generation, {generation}"),
            Error::Generation(error) => write!(f, "the provider did not take the civilization's generation: {error}"),
            Error::Info(error) => write!(f, "the provider did not answer its info: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Generation(error) => Some(error),
            Error::Info(error) => Some(error),
            Error::Ended | Error::Stale(_) => None,
        }
    }
}
