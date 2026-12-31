//! The answer, or why there is none.

use std::fmt;

use super::Answer;
use crate::shared::error::Error;
use crate::wire::decode::{Decode, over};
use crate::wire::encode::{Encode, Writer};

/// The program's answer, or why it gave none.
///
/// A payload leads with one byte saying which: `0` for
/// [`Answer`](Self::Answer), `1` for [`Error`](Self::Error). The rest is
/// that variant's own JSON.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// What the program said. Tag `0`.
    Answer(Answer),
    /// It said nothing that can be read as an answer, and this is why.
    /// Tag `1`.
    Error(Error),
    /// The answer, or the error, is over
    /// [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE), and is not sent: nothing
    /// is authorized by it. Tag `2`.
    ///
    /// One sent over the limit all the same is read as this.
    TooLarge,
}

/// Tag for [`Frame::Answer`].
const ANSWER: u8 = 0;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 1;

/// Tag for [`Frame::TooLarge`].
const TOO_LARGE: u8 = 2;

impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::TooLarge => {
                out.extend_from_slice(&[TOO_LARGE]);
                Ok(())
            }
            Frame::Answer(answer) => {
                out.extend_from_slice(&[ANSWER]);
                serde_json::to_writer(out, answer)
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if over(rest) {
            return Ok(Frame::TooLarge);
        }
        match *tag {
            TOO_LARGE => Ok(Frame::TooLarge),
            ANSWER => crate::wire::decode::json(rest).map(Frame::Answer).map_err(FrameError::Body),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Body),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An authorizer's answer that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's two.
    UnknownTag(u8),
    /// The answer or the error did not parse.
    Body(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("authorizer response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown authorizer response frame tag {tag}"),
            FrameError::Body(error) => write!(f, "authorizer response did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
