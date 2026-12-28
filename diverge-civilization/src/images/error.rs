//! Why the images on a provider could not be asked after.

use std::fmt;

use diverge_sdk::shared::error;

use crate::serve::reply;

/// The provider could not be asked, or its listing failed: why, in a
/// sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl Error {
    /// The wire's error for this.
    pub fn error(&self) -> error::Error {
        reply::failure(self)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A provider's error as one sentence: its `error` member when it has
/// one, else the whole value.
pub fn describe(error: &error::Error) -> String {
    match error.0.get("error").and_then(|text| text.as_str()) {
        Some(text) => text.to_string(),
        None => error.0.to_string(),
    }
}
