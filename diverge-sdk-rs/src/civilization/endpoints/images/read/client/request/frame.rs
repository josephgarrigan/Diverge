//! What a client's request frame carries for the civilization's read scope.

use serde::{Deserialize, Serialize};

use crate::shared::Identity;
use crate::shared::containers::request::Image;
use crate::shared::relay::Relay;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// Open a read scope on the civilization: the question whether it can supply
/// the ONE image this request names, and, where it can, a scope to ask
/// on channels for that image's manifests, blobs, proof and
/// DIVERGE.md. See [`read`](super::super::super) for whom the civilization
/// asks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Frame {
    /// The justification for running this command: why it is being run, in
    /// the caller's words. Mostly for the caller's authorizer to read: see
    /// [`authorizer`](crate::civilization::authorizer). Absent, none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
    /// Served by another civilization: see [`Relay`]. Absent, served here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<Relay>,
    /// The image: see [`Image`]. The digest is the image; the
    /// references are where a provider may fetch it from.
    pub image: Image,
    /// The platforms wanted of the image: one or more, each once,
    /// each a [platform string](crate::shared::platform::of) such as
    /// `linux/amd64`. The civilization looks until it has found a source for
    /// every one, and reports no platform that is not among them.
    /// Absent, any platform will do: the first source that can supply
    /// anything of the image ends the looking.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "platforms")]
    pub platforms: Option<Vec<String>>,
    /// The remote civilizations the civilization does not ask, by the identities
    /// they answer as. A civilization asking another sends every identity it
    /// was itself told to ignore, and its own. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<Identity>,
}

/// The platforms wanted, where the member is present: one or more,
/// as [`platform::some`](crate::shared::platform::some) reads them.
fn platforms<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<String>>, D::Error> {
    crate::shared::platform::some(deserializer).map(Some)
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. See the table in
/// [`endpoints`](crate::civilization::endpoints) for the whole allocation.
const TAG: u8 = 145;

/// JSON, as every request of the civilization's is.
impl Encode for Frame {
    /// The ordinary JSON failure. The tag cannot fail.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&[TAG]);
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if *tag != TAG {
            return Err(FrameError::UnexpectedTag(*tag));
        }
        serde_json::from_slice(rest).map_err(FrameError::Body)
    }
}

/// An images read request frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    UnexpectedTag(u8),
    /// The request did not parse.
    Body(serde_json::Error),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Empty => f.write_str("images read request frame is empty"),
            FrameError::UnexpectedTag(tag) => write!(f, "expected images read request tag {TAG}, found {tag}"),
            FrameError::Body(error) => write!(f, "images read request did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) => Some(error),
            FrameError::Empty | FrameError::UnexpectedTag(_) => None,
        }
    }
}
