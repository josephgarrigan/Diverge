//! What a client's request frame carries for a requests create.

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use rmcp::model::ContentBlock;
use serde::{Deserialize, Serialize};

use crate::shared::relay::Relay;

use super::To;

/// Make a request of others, and wait for the one answer it gets. See
/// [`create`](super::super::super) for what the civilization does with it
/// and what the request is judged by.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    /// The request: its content, in order, as a chat message's is.
    /// The civilization reads none of it, and every party it is made of
    /// lists it as it is.
    pub request: Vec<ContentBlock>,
    /// Whether the request takes an answer. `true`: any party it is
    /// made of may answer it, and the first answer the civilization takes
    /// ends it. `false`: no answer to it is taken,
    /// and it stands until the caller takes it back or the caller's
    /// scope ends. Every create states it: there is no default, and a
    /// request without it is not read.
    pub respondable: bool,
    /// Whom it is made of: see [`To`].
    pub to: To,
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. See the table in
/// [`endpoints`](crate::civilization::endpoints) for the whole allocation.
const TAG: u8 = 166;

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

/// A request frame of a requests create that could not be read.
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
            FrameError::Empty => f.write_str("the request frame of a requests create is empty"),
            FrameError::UnexpectedTag(tag) => write!(f, "expected the request tag {TAG} of a requests create, found {tag}"),
            FrameError::Body(error) => write!(f, "the request of a requests create did not parse: {error}"),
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
