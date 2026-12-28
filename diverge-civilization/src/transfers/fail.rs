//! Why a transfer did not land.

use std::fmt;


/// The transfer's answers that are not `Transferred`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fail {
    /// No source is the one named, or nothing is at the path.
    NotFound,
    /// The destination names an agent or a tool that is none.
    NoDestination,
    /// It failed, in a sentence; a file is at the destination whole
    /// or as it was, and files that landed stay.
    Error(String),
    /// The client cancelled the request, or left: the copy stopped
    /// where it was, and files that landed stay.
    Cancelled,
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fail::NotFound => f.write_str("nothing is at the source"),
            Fail::NoDestination => f.write_str("the destination is none"),
            Fail::Error(error) => f.write_str(error),
            Fail::Cancelled => f.write_str("the transfer was cancelled"),
        }
    }
}
