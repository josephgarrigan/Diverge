//! What a server's response frame carries for a delete.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

/// A delete's answer: the identity is gone, no identity is the one
/// named, unauthorized, the identity is in use or is one that is not deleted
/// here, or a failure.
///
/// A delete is one question and one reply, so there is exactly one of these
/// per scope, before the finish that ends it. A payload leads with one byte
/// saying which — `0` for [`Deleted`](Self::Deleted), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`Unauthorized`](Self::Unauthorized), `7` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `8` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `3` for
/// [`Error`](Self::Error), `4` for [`Filesystem`](Self::Filesystem), `5`
/// for [`Own`](Self::Own), `6` for [`InUse`](Self::InUse) — and only the
/// error carries anything after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound) is an ANSWER: the civilization looked, and no
/// identity is the one named; nothing changed and nothing is retried. An
/// [`Error`](Self::Error) is the absence of an answer: the civilization could
/// not delete it, for whatever reason it knows.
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
/// tag byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The identity is gone from the civilization's database, with its key
    /// and its tags.
    /// Tag `0`.
    Deleted,
    /// No identity is the one named; nothing changed. Tag `1`.
    NotFound,
    /// The authorizer refused the request; nothing changed. Tag `2`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `7`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `8`.
    UnauthorizedWithMessage(String),
    /// The identity is a file on the civilization's host and not in its
    /// database: it is removed there. Nothing changed. Tag `4`.
    Filesystem,
    /// The identity is the civilization's own, which is not deleted; nothing
    /// changed. Tag `5`.
    Own,
    /// A record of a remote civilization names the identity as our account
    /// there: the record is deleted first. Nothing changed. Tag `6`.
    InUse,
    /// A failure. Tag `3`.
    ///
    /// Nothing changed. See
    /// [`shared::error::Error`](crate::shared::error::Error) for why it
    /// says so little.
    Error(Error),
}

/// Tag for [`Frame::Deleted`].
const DELETED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 2;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 7;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 8;

/// Tag for [`Frame::Filesystem`].
const FILESYSTEM: u8 = 4;

/// Tag for [`Frame::Own`].
const OWN: u8 = 5;

/// Tag for [`Frame::InUse`].
const IN_USE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 3;

/// A tag, and — for the error alone — that variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Deleted => {
                out.extend_from_slice(&[DELETED]);
                Ok(())
            }
            Frame::NotFound => {
                out.extend_from_slice(&[NOT_FOUND]);
                Ok(())
            }
            Frame::Unauthorized => {
                out.extend_from_slice(&[UNAUTHORIZED]);
                Ok(())
            }
            Frame::Filesystem => {
                out.extend_from_slice(&[FILESYSTEM]);
                Ok(())
            }
            Frame::Own => {
                out.extend_from_slice(&[OWN]);
                Ok(())
            }
            Frame::InUse => {
                out.extend_from_slice(&[IN_USE]);
                Ok(())
            }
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
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            DELETED => Ok(Frame::Deleted),
            NOT_FOUND => Ok(Frame::NotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            FILESYSTEM => Ok(Frame::Filesystem),
            OWN => Ok(Frame::Own),
            IN_USE => Ok(Frame::InUse),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A delete response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's nine.
    UnknownTag(u8),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("identities delete response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown identities delete response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "identities delete error did not parse: {error}"),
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
