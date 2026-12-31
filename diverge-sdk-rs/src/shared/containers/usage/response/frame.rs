//! What a server's response frame carries for a container's usage.

use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

use serde::Serialize;

use super::Usage;

/// How much of its memory, or of its own disk, a running container is
/// using — which of the two is the channel's to say, and the answer
/// is in one form.
///
/// A payload leads with one byte saying which — `0` for
/// [`Usage`](Self::Usage), `1` for
/// [`Unsupported`](Self::Unsupported), `2` for [`Error`](Self::Error)
/// — and the first and the last carry JSON after it.
///
/// # Exactly one, then the finish
///
/// The provider sends exactly one of these on the channel and
/// finishes the channel. Nothing follows it: a caller that wants the
/// count again opens the channel again. A finish that none of these
/// precedes is a request that did not decode.
///
/// # As JSON
///
/// For a client that prints what the provider answered: the variant,
/// snake case, over its payload — `{"usage":{"bytes":…}}`,
/// `"unsupported"`, `{"error":…}`. The wire is the tag byte and the
/// payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The count, as the provider measured it when it answered. Tag
    /// `0`.
    Usage(Usage),
    /// The provider does not hold this count out: its `containers`
    /// capability says `false` of it, or does not name it. Nothing is
    /// measured. Tag `1`.
    Unsupported,
    /// The provider holds the count out and could not take it: why.
    /// Tag `2`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Usage`].
const USAGE: u8 = 0;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 1;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 2;

/// A tag, and — for the count and the error — that variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answer cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Usage(usage) => {
                out.extend_from_slice(&[USAGE]);
                serde_json::to_writer(out, usage)
            }
            Frame::Unsupported => {
                out.extend_from_slice(&[UNSUPPORTED]);
                Ok(())
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Four ways to fail, and two of them are JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            USAGE => crate::wire::decode::json(rest).map(Frame::Usage).map_err(FrameError::Usage),
            UNSUPPORTED => Ok(Frame::Unsupported),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A usage response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's three.
    UnknownTag(u8),
    /// The count did not parse.
    Usage(serde_json::Error),
    /// The error did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("usage response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown usage response frame tag {tag}"),
            FrameError::Usage(error) => write!(f, "usage did not parse: {error}"),
            FrameError::Error(error) => write!(f, "usage error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Usage(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
