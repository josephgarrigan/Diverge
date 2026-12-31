//! What a server's response frame carries for a create.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

/// A create's answer: the account exists, one with its identity exists
/// already, no such authorizer, unauthorized, or a failure.
///
/// A create is one question and one reply, so there is exactly one of
/// these per scope, before the finish that ends it. A payload leads
/// with one byte saying which — `0` for [`Created`](Self::Created), `1`
/// for [`Exists`](Self::Exists), `2` for [`AuthorizerNotFound`](Self::AuthorizerNotFound), `3`
/// for [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `4` for [`Error`](Self::Error) —
/// and the rest is that variant's own JSON: nothing for the bare
/// answers, the error for the last.
///
/// # Answers, and one failure
///
/// [`Exists`](Self::Exists) and [`AuthorizerNotFound`](Self::AuthorizerNotFound) are ANSWERS:
/// the civilization looked, and the name or the identity is an account's
/// already, or the authorizer named is none it has, and in either case nothing
/// was created and nothing is retried. An [`Error`](Self::Error) is the
/// absence of an answer: the civilization could not create the account, for
/// whatever reason it knows.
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
    /// The account exists, with its authorizer. Tag `0`.
    Created,
    /// The identity is an account's already, an administrator's among
    /// them; nothing was created. Tag `1`.
    Exists,
    /// The authorizer names a tool template, or a tool of an agent's,
    /// the civilization does not have; nothing was created. Tag `2`.
    AuthorizerNotFound,
    /// The authorizer refused the request; nothing changed. Tag `3`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `5`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `6`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `4`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Created`].
const CREATED: u8 = 0;

/// Tag for [`Frame::Exists`].
const EXISTS: u8 = 1;

/// Tag for [`Frame::AuthorizerNotFound`].
const AUTHORIZER_NOT_FOUND: u8 = 2;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// A tag, then the variant's own JSON, if it has any.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Created => {
                out.extend_from_slice(&[CREATED]);
                Ok(())
            }
            Frame::Exists => {
                out.extend_from_slice(&[EXISTS]);
                Ok(())
            }
            Frame::AuthorizerNotFound => {
                out.extend_from_slice(&[AUTHORIZER_NOT_FOUND]);
                Ok(())
            }
            Frame::Unauthorized => {
                out.extend_from_slice(&[UNAUTHORIZED]);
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
    /// Four ways to fail, and each names which half failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CREATED => Ok(Frame::Created),
            EXISTS => Ok(Frame::Exists),
            AUTHORIZER_NOT_FOUND => Ok(Frame::AuthorizerNotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A create response frame that could not be read.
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
            FrameError::Empty => f.write_str("accounts create response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown accounts create response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "accounts create error did not parse: {error}"),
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
