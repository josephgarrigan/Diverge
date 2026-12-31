//! What a server's response frame carries for a filetree.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;
use crate::shared::filetree;

/// A filetree's answer: one change on the container's tree, no agent is
/// the one named, unauthorized, or a failure.
///
/// A filetree is a stream: a snapshot of the whole container, then one
/// frame per change, for as long as the scope lives — until the client
/// cancels, or the agent is deleted — and then the finish; or exactly one
/// [`NotFound`](Self::NotFound), then the finish; or exactly one
/// [`Unauthorized`](Self::Unauthorized), then the finish; or frames and
/// then exactly one error, then the finish. A payload leads with one byte
/// saying which — `0` for [`Filetree`](Self::Filetree), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`Unauthorized`](Self::Unauthorized), `4` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `5` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `3` for
/// [`Error`](Self::Error) — and the rest is that variant's own bytes: a
/// [`filetree`](crate::shared::filetree) frame in postcard for the first,
/// as the provider protocol carries one, nothing for the next two, the
/// error's JSON for the last.
///
/// # The whole container
///
/// The tree is the container's root, whole, as the provider sends it.
/// Every path is from the container's root.
///
/// # A failure after frames
///
/// [`NotFound`](Self::NotFound) is an ANSWER: no agent is the one
/// named, and nothing was sent. An [`Error`](Self::Error) is a failure:
/// the civilization could not watch the container, or could no longer, in its
/// own words. Frames sent before the failure precede the error; none
/// follow it.
///
/// # Unauthorized
///
/// [`Unauthorized`](Self::Unauthorized),
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage) and
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError) are answers
/// every endpoint has: the authorizer of whoever the request is served
/// for refused it, saying more or not,
/// or gave no answer, and nothing was done. Each
/// comes alone, with nothing before it, then the finish. Nothing is
/// retried. See [`authorizer`](crate::civilization::authorizer).
///
/// # As JSON
///
/// For a client that prints what the civilization answered: the variant,
/// snake case, over its payload — `{"found":…}`, `{"error":…}` — and
/// a bare variant the string alone — `"not_found"`. The wire is the
/// tag byte and the payload, never this. The filetree frame inside is
/// written tagged, as [`json`](crate::shared::filetree::response::json)
/// writes it: `{"filetree":{"type":"snapshot",…}}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// One change on the container's tree: the snapshot first, then one
    /// per change. Tag `0`.
    Filetree(#[serde(serialize_with = "filetree::response::json::frame")] filetree::response::Frame),
    /// No agent is the one named; nothing was sent. Tag `1`.
    NotFound,
    /// The authorizer refused the request; nothing was sent. Tag `2`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `4`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `5`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `3`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Filetree`].
const FILETREE: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 2;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 4;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 5;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 3;

/// Two formats, and the tag chooses between them: a filetree frame is
/// postcard's, as it is everywhere a filetree travels; the error is
/// JSON, as every error of the civilization's is; the bare answers carry
/// nothing.
impl Encode for Frame {
    /// One failure per half, and they are different libraries'.
    type Error = FrameEncodeError;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), FrameEncodeError> {
        match self {
            Frame::Filetree(frame) => {
                out.extend_from_slice(&[FILETREE]);
                frame.encode(out).map_err(FrameEncodeError::Tree)
            }
            Frame::NotFound => {
                out.extend_from_slice(&[NOT_FOUND]);
                Ok(())
            }
            Frame::Unauthorized => {
                out.extend_from_slice(&[UNAUTHORIZED]);
                Ok(())
            }
            Frame::UnauthorizedWithError(error) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_ERROR]);
                error.encode(out).map_err(FrameEncodeError::Error)
            }
            Frame::UnauthorizedWithMessage(message) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_MESSAGE]);
                serde_json::to_writer(out, message).map_err(FrameEncodeError::Error)
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out).map_err(FrameEncodeError::Error)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Four ways to fail, and each names which half failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            FILETREE => filetree::response::Frame::decode(rest).map(Frame::Filetree).map_err(FrameError::Tree),
            NOT_FOUND => Ok(Frame::NotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A agents filetree response that could not be written.
#[derive(Debug)]
pub enum FrameEncodeError {
    /// The tree did not serialize.
    Tree(postcard::Error),
    /// The error or the message did not serialize.
    Error(serde_json::Error),
}

impl fmt::Display for FrameEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameEncodeError::Tree(error) => write!(f, "agents filetree tree did not serialize: {error}"),
            FrameEncodeError::Error(error) => write!(f, "agents filetree error did not serialize: {error}"),
        }
    }
}

impl std::error::Error for FrameEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameEncodeError::Tree(error) => Some(error),
            FrameEncodeError::Error(error) => Some(error),
        }
    }
}

/// A agents filetree response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's six.
    UnknownTag(u8),
    /// The filetree frame did not decode.
    Tree(postcard::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents filetree response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents filetree response frame tag {tag}"),
            FrameError::Tree(error) => write!(f, "agents filetree frame did not decode: {error}"),
            FrameError::Error(error) => write!(f, "agents filetree error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Tree(error) => Some(error),
            FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
