//! What a server's response frame carries for a requests create.

use serde::Serialize;
use std::fmt;

use super::{Created, Responded};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

/// What becomes of a request, or the one refusal that ends the create.
///
/// A create is a stream with an end: [`Created`](Self::Created),
/// first; then [`Responded`](Self::Responded) and the finish — or,
/// where the
/// caller took the request back or went, the finish with no
/// `Responded` before it. A create that is refused is exactly one of
/// [`Unauthorized`](Self::Unauthorized), [`NoRecipient`](Self::NoRecipient) and
/// [`Error`](Self::Error), with nothing before it, then the finish.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own JSON; a bare answer carries nothing after its tag.
///
/// # Unauthorized
///
/// [`Unauthorized`](Self::Unauthorized), tag `3`,
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), tag `6`
/// and then the message, and
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), tag `1`
/// and then the error, are answers every endpoint has: the authorizer
/// of whoever the request is served for refused it, saying more or not,
/// or gave no answer,
/// and nothing was done. Each comes alone, with nothing before it,
/// then the finish. Nothing is retried. See
/// [`authorizer`](crate::civilization::authorizer).
///
/// # As JSON
///
/// For a client that prints what the civilization answered: the variant,
/// snake case, over its payload, and a bare variant the string alone.
/// The wire is the tag byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The request exists. Tag `0`.
    Created(Created),
    /// It was answered. Tag `2`; tag `1` is retired, and once said that
    /// a listener was sent it.
    Responded(Responded),
    /// The caller's authorizer refused it. Tag `3`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `1`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `6`.
    UnauthorizedWithMessage(String),
    /// The request is made of nobody: no account, no agent and no tool there
    /// is is one it addresses. Tag `4`.
    NoRecipient,
    /// A failure. Tag `5`.
    Error(Error),
}

/// Tag for [`Frame::Created`].
const CREATED: u8 = 0;

/// Tag for [`Frame::Responded`].
const RESPONDED: u8 = 2;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 1;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::NoRecipient`].
const NO_RECIPIENT: u8 = 4;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 5;

/// The tag, then the variant's own JSON; a bare answer carries
/// nothing after its tag.
impl Encode for Frame {
    /// The ordinary JSON failure. The tag cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        let bare = |out: &mut Writer<'_>, tag: u8| {
            out.extend_from_slice(&[tag]);
            Ok(())
        };
        match self {
            Frame::Created(value) => {
                out.extend_from_slice(&[CREATED]);
                serde_json::to_writer(out, value)
            }
            Frame::Responded(value) => {
                out.extend_from_slice(&[RESPONDED]);
                serde_json::to_writer(out, value)
            }
            Frame::Unauthorized => bare(out, UNAUTHORIZED),
            Frame::NoRecipient => bare(out, NO_RECIPIENT),
            Frame::UnauthorizedWithError(error) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_ERROR]);
                error.encode(out)
            }
            Frame::UnauthorizedWithMessage(message) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_MESSAGE]);
                serde_json::to_writer(out, message)
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Four ways to fail, and two of them are a parse.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CREATED => serde_json::from_slice(rest).map(Frame::Created).map_err(FrameError::Body),
            RESPONDED => serde_json::from_slice(rest).map(Frame::Responded).map_err(FrameError::Body),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            NO_RECIPIENT => Ok(Frame::NoRecipient),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A response frame of a requests create that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's seven.
    UnknownTag(u8),
    /// What the tag promised did not parse.
    Body(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("the response frame of a requests create is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown response frame tag {tag} of a requests create"),
            FrameError::Body(error) => write!(f, "an answer of a requests create did not parse: {error}"),
            FrameError::Error(error) => write!(f, "an error of a requests create did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
