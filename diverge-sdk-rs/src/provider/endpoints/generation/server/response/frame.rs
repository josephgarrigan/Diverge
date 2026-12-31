//! What a server's response frame carries for a generation request.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::super::super::Generation;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// What a stale statement is answered with: the generation it was
/// compared with, which the one stated is less than.
///
/// ```json
/// {"generation":"1766200000000000"}
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Stale {
    /// The greatest generation any other connection of the identity
    /// is in.
    pub generation: Generation,
}

/// A generation request's answer: taken, or stale.
///
/// A payload leads with one byte saying which — `0` for
/// [`Current`](Self::Current), `1` for [`Stale`](Self::Stale) — and
/// the rest is nothing for `Current`, or the [`Stale`] as JSON.
///
/// | the scope | means |
/// |-----------|-------|
/// | current, then a finish | the connection is in the generation it stated; every other connection of the identity in a lesser one is told to end |
/// | stale, then a finish | another connection of the identity is in a greater generation; the provider ends the connection |
/// | a finish alone | the connection is ending already, and nothing was judged |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Frame {
    /// The generation stated is taken. Tag `0`.
    ///
    /// Carries nothing. Sent first and alone, and the finish follows
    /// it.
    Current,
    /// The generation stated is less than that of another connection
    /// of the identity. Tag `1`.
    ///
    /// Sent first and alone; the finish follows it, and the provider
    /// ends the connection.
    Stale(Stale),
}

/// Tag for [`Frame::Current`].
const CURRENT: u8 = 0;

/// Tag for [`Frame::Stale`].
const STALE: u8 = 1;

impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Current => {
                out.extend_from_slice(&[CURRENT]);
                Ok(())
            }
            Frame::Stale(stale) => {
                out.extend_from_slice(&[STALE]);
                serde_json::to_writer(out, stale)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CURRENT => Ok(Frame::Current),
            STALE => crate::wire::decode::json(rest).map(Frame::Stale).map_err(FrameError::Stale),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A generation response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is neither of this frame's two.
    UnknownTag(u8),
    /// The stale answer did not parse.
    Stale(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("generation response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown generation response frame tag {tag}"),
            FrameError::Stale(error) => write!(f, "generation stale answer did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Stale(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
