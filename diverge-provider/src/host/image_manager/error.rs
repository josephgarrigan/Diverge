//! Why the Store could not list, push, prove or
//! remove an image, or say whether one is held.

use std::fmt;
use std::io;

use diverge_sdk::shared::error;
use serde_json::json;

use crate::host::tools;

/// What [`ImageManager`](super::ImageManager) fails with: the store
/// absent, a request refused, or a tool or the host not answering.
#[derive(Debug)]
pub enum Error {
    /// The configuration names no Store.
    Absent,
    /// Podman could not be asked something.
    Podman(tools::Error),
    /// A file or directory of the store could not be read or made.
    Io(io::Error),
    /// An image's record did not parse.
    Json(serde_json::Error),
    /// The operating system's random source did not answer, so no
    /// nonce could be drawn.
    Random(String),
    /// A registry that answered that it serves the image failed to
    /// supply it, or supplied bytes that are not their digest's; or,
    /// with no reference serving the image, a registry could not be
    /// asked whether it does.
    Registry(String),
    /// Whoever asked is gone, or cancelled it.
    Stopped,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Absent => f.write_str("this provider keeps no Store"),
            Error::Podman(error) => write!(f, "podman did not answer: {error}"),
            Error::Io(error) => write!(f, "the store could not be read or written: {error}"),
            Error::Json(error) => write!(f, "an image's record did not parse: {error}"),
            Error::Random(error) => write!(f, "no nonce could be drawn: {error}"),
            Error::Registry(error) => write!(f, "the registry did not answer for the image: {error}"),
            Error::Stopped => f.write_str("it was cancelled"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Podman(error) => Some(error),
            Error::Io(error) => Some(error),
            Error::Json(error) => Some(error),
            Error::Absent | Error::Random(_) | Error::Registry(_) | Error::Stopped => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Error::Json(error)
    }
}

/// What the protocol puts on the wire for one of these.
///
/// ```json
/// {"kind":"registry","error":"the registry did not answer for the image: …"}
/// ```
impl From<Error> for error::Error {
    fn from(error: Error) -> Self {
        let kind = match &error {
            Error::Absent => "absent",
            Error::Podman(_) => "podman",
            Error::Io(_) => "io",
            Error::Json(_) => "record",
            Error::Random(_) => "random",
            Error::Registry(_) => "registry",
            Error::Stopped => "cancelled",
        };
        error::Error(json!({
            "kind": kind,
            "error": error.to_string(),
        }))
    }
}
