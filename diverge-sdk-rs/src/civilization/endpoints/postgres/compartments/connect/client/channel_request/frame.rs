//! The channels a client opens on a connection.
//!
//! The rules:
//!
//! 1. `Close` ends the session: it is the scope's cancel (see
//!    [`cancel`](crate::wire::cancel)), which the civilization answers with
//!    the channel's bare finish, and then the scope's.
//! 2. `Bytes` is answered by the channel's finish, and nothing before
//!    it, once the civilization has taken the bytes toward the database. A
//!    client sends its next `Bytes` once the last is finished, which
//!    is what keeps them in order; where the bytes are cut is the
//!    client's to choose, and means nothing.
//! 3. A channel opened after the session ended is answered by its
//!    finish and does nothing.

use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// One channel on a connection: one byte of tag, then nothing for
/// `Close`, and the bytes as they are for `Bytes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame<'a> {
    /// Tag `0`: end the session.
    Close,
    /// Tag `1`: these bytes of the frontend protocol, for the
    /// database.
    Bytes(&'a [u8]),
}

const CLOSE: u8 = 0;
const BYTES: u8 = 1;

/// What the request says of cancels: [`Frame::Close`] ends its scope,
/// and none of its channels is cancelled apart from it.
pub const CANCELS: crate::wire::cancel::Cancels = crate::wire::cancel::Cancels::scope(CLOSE);

impl Encode for Frame<'_> {
    /// Nothing here can fail to encode.
    type Error = std::convert::Infallible;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Close => out.extend_from_slice(&[CLOSE]),
            Frame::Bytes(bytes) => {
                out.extend_from_slice(&[BYTES]);
                out.extend_from_slice(bytes);
            }
        }
        Ok(())
    }
}

impl<'a> Decode<'a> for Frame<'a> {
    type Error = FrameError;

    fn decode(bytes: &'a [u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CLOSE => Ok(Frame::Close),
            BYTES => Ok(Frame::Bytes(rest)),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A channel request that did not decode.
#[derive(Debug)]
pub enum FrameError {
    /// No tag at all.
    Empty,
    /// A tag no variant is.
    UnknownTag(u8),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("postgres compartments connect channel request frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown postgres compartments connect channel request tag {tag}"),
        }
    }
}

impl std::error::Error for FrameError {}
