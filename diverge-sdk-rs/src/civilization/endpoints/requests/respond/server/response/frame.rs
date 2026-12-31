//! What a server's response frame carries for a respond.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

/// A respond's answer: the answer was taken, no pending request made of
/// the caller has the id, the request takes no answer, unauthorized, or a
/// failure.
///
/// A respond is one question and one reply, so there is exactly one of
/// these per scope, before the finish that ends it. A payload leads with
/// one byte saying which — `0` for [`Responded`](Self::Responded), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`NotRespondable`](Self::NotRespondable), `3` for
/// [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `4` for
/// [`Error`](Self::Error) — and only the error carries anything after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound) and
/// [`NotRespondable`](Self::NotRespondable) are ANSWERS: the civilization
/// looked, and either no request pending made of the caller has the id
/// — none ever had it, it was answered already, its creator took it
/// back, or it is made of others — or one does and takes no answer. In
/// either case nothing changed. An [`Error`](Self::Error) is the absence
/// of an answer: the civilization could not take it, for whatever reason it
/// knows.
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
/// snake case, over its payload — `{"error":…}` — and a bare variant
/// the string alone — `"responded"`, `"not_found"`. The wire is the tag
/// byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The answer was taken: it is the request's, and its creator is
    /// sent it. Tag `0`.
    Responded,
    /// No request pending made of the caller has the id; nothing
    /// changed. Tag `1`.
    NotFound,
    /// The request takes no answer; it stands as it did. Tag `2`.
    NotRespondable,
    /// The account the request is served for is one no more; nothing
    /// changed. Tag `3`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `5`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `6`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `4`.
    ///
    /// Nothing changed. See
    /// [`shared::error::Error`](crate::shared::error::Error) for why it
    /// says so little.
    Error(Error),
}

/// Tag for [`Frame::Responded`].
const RESPONDED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::NotRespondable`].
const NOT_RESPONDABLE: u8 = 2;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// A tag, and — for the error alone — that variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        let tag = match self {
            Frame::Responded => RESPONDED,
            Frame::NotFound => NOT_FOUND,
            Frame::NotRespondable => NOT_RESPONDABLE,
            Frame::Unauthorized => UNAUTHORIZED,
            Frame::UnauthorizedWithError(error) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_ERROR]);
                return error.encode(out);
            }
            Frame::UnauthorizedWithMessage(message) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_MESSAGE]);
                return serde_json::to_writer(out, message);
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                return error.encode(out);
            }
        };
        out.extend_from_slice(&[tag]);
        Ok(())
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            RESPONDED => Ok(Frame::Responded),
            NOT_FOUND => Ok(Frame::NotFound),
            NOT_RESPONDABLE => Ok(Frame::NotRespondable),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A respond response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's seven.
    UnknownTag(u8),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("requests respond response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown requests respond response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "requests respond error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
