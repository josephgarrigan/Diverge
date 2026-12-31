//! What a client's request frame carries for a delete.

use serde::{Deserialize, Serialize};
use crate::shared::relay::Relay;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// Ask the civilization to delete a template, by id.
///
/// The id is the one a [`create`](crate::civilization::endpoints::tools::templates::create)
/// answered — the template's hash — compared as the civilization compares
/// ids and not read. A template any tool is made
/// from is not deleted, and the civilization says so with a variant of its
/// own, because a caller acts on it differently from a failure: it
/// deletes every tool of the template, each with a
/// [`tools::delete`](crate::civilization::endpoints::tools::delete), and
/// asks again.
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
    /// The template's id, as its create answered it.
    pub id: String,
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. The frame layer does not discriminate them
/// — [`ClientFrame::Request`](crate::wire::frame::client::ClientFrame::Request)
/// is one type carrying bytes — so the distinction has to be in the
/// bytes, and each request owns the value that names it.
///
/// See the table in [`endpoints`](crate::civilization::endpoints) for the whole
/// allocation. The values are chosen across modules that do not know
/// about each other, so the table is the only place they can be seen
/// at once.
const TAG: u8 = 28;

/// JSON, as the rest of the civilization's requests are: one string.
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

/// A tools templates delete request frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    ///
    /// A reader that dispatched on the tag will not see this. One that
    /// assumed which request it held, and was wrong, will — which is
    /// the point of checking a tag rather than skipping it.
    UnexpectedTag(u8),
    /// The request did not parse.
    Body(serde_json::Error),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Empty => f.write_str("tools templates delete request frame is empty"),
            FrameError::UnexpectedTag(tag) => {
                write!(f, "expected tools templates delete request tag {TAG}, found {tag}")
            }
            FrameError::Body(error) => {
                write!(f, "tools templates delete request did not parse: {error}")
            }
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
