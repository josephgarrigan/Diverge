//! What a client's request frame carries for a generation request.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::super::super::Generation;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// State the generation this connection is in. One JSON object behind
/// the tag, of exactly one member, the `generation`:
///
/// ```json
/// {"generation":"1766200000000000"}
/// ```
///
/// See [`generation`](super::super::super) for what the provider does
/// with it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Frame {
    /// The generation: a string of ASCII digits, as
    /// [`Generation`] states.
    pub generation: Generation,
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. The frame layer does not discriminate them
/// — [`ClientFrame::Request`](crate::wire::frame::client::ClientFrame::Request)
/// is one type carrying bytes — so the distinction has to be in the
/// bytes, and each request owns the value that names it.
///
/// See the table in [`endpoints`](crate::provider::endpoints) for the whole
/// allocation. The values are chosen across modules that do not know
/// about each other, so the table is the only place they can be seen
/// at once.
const TAG: u8 = 24;

impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&[TAG]);
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Frame {
    /// See [`FrameError`].
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if *tag != TAG {
            return Err(FrameError::UnexpectedTag(*tag));
        }
        crate::wire::decode::json(rest).map_err(FrameError::Body)
    }
}

/// A generation request that did not decode.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    UnexpectedTag(u8),
    /// The JSON behind the tag did not parse: not an object with a
    /// `generation`, or a `generation` that is not digits.
    Body(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("generation request frame is empty"),
            FrameError::UnexpectedTag(tag) => write!(f, "expected generation request tag {TAG}, found {tag}"),
            FrameError::Body(error) => write!(f, "generation request did not parse: {error}"),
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
