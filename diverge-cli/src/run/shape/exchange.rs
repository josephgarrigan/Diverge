//! The executors' failures, told apart.

use diverge_sdk::civilization::client::one_shot;
use diverge_sdk::civilization::client::stream::{OpenError, StreamError};
use diverge_sdk::civilization::client::upload::UploadError;
use std::fmt::Display;

use crate::run::Error;

/// The one failure that is told apart: the connection closing with
/// no answer, which is how the civilization refuses an identity —
/// [`Error::Rejected`] — and every other as the executor's own words.
pub fn one_shot<Q: Display, A: Display>(error: one_shot::Error<Q, A>) -> Error {
    match error {
        one_shot::Error::Closed | one_shot::Error::Send(_) => Error::Rejected,
        other => Error::Exchange(other.to_string()),
    }
}

/// Likewise, for a scope that could not be opened.
pub fn open<Q: Display>(error: OpenError<Q>) -> Error {
    match error {
        OpenError::Send(_) => Error::Rejected,
        other => Error::Exchange(other.to_string()),
    }
}

/// Likewise, for a stream that failed after it had `answered`: an
/// identity that was answered is one the civilization admits, so the
/// connection ending then is the exchange cut short and no refusal.
pub fn broken<E: Display>(error: StreamError<E>, answered: bool) -> Error {
    match error {
        StreamError::Closed if answered => Error::Exchange(error.to_string()),
        other => stream(other),
    }
}

/// Likewise, for a stream that failed before any answer.
pub fn stream<E: Display>(error: StreamError<E>) -> Error {
    match error {
        StreamError::Closed => Error::Rejected,
        other => Error::Exchange(other.to_string()),
    }
}

/// Likewise, for an upload.
pub fn upload<Q: Display, A: Display>(error: UploadError<Q, A>) -> Error {
    match error {
        UploadError::Closed | UploadError::Send(_) => Error::Rejected,
        other => Error::Exchange(other.to_string()),
    }
}
