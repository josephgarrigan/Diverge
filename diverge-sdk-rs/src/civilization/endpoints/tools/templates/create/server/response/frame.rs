//! What a server's response frame carries for a templates create.

use serde::Serialize;
use std::fmt;

use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// A create's answer: the template is made, under this id; a template
/// of the same hash was made before, and this is its id; or a
/// failure.
///
/// A create is one question and one reply, so there is exactly one of these
/// per scope, before the finish that ends it. A payload leads with one byte
/// saying which — `0` for [`Created`](Self::Created), `1` for
/// [`Exists`](Self::Exists), `2` for [`Unauthorized`](Self::Unauthorized),
/// `4` for [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `5` for
/// [`AuthorizerNotFound`](Self::AuthorizerNotFound), `3` for
/// [`Error`](Self::Error) — and the rest is that variant's own JSON: the id
/// as a JSON string for the first two, the error for the third.
///
/// # Exists is not a failure
///
/// [`Exists`](Self::Exists) is an ANSWER: the civilization holds a template
/// of exactly this hash already, and it made nothing — the id
/// answered is the one that template has, and nothing is retried. An
/// [`Error`](Self::Error) is the absence of an answer: the template
/// could not be made, for whatever reason the civilization knows, and
/// nothing is held.
///
/// [`AuthorizerNotFound`](Self::AuthorizerNotFound) is an answer too, of
/// the template and not of the caller: see
/// [`authorizer`](crate::civilization::authorizer).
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
    /// The template is made, and this is its id. Tag `0`.
    Created(String),
    /// A template of the same hash was made before, and this is its
    /// id; nothing was made. Tag `1`.
    Exists(String),
    /// The authorizer refused the request; nothing changed. Tag `2`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `4`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `6`.
    UnauthorizedWithMessage(String),
    /// The template's own `authorizer` names a tool template, or a tool
    /// of an agent's, the civilization does not have; nothing was made.
    /// Tag `5`.
    AuthorizerNotFound,
    /// A failure. Tag `3`.
    ///
    /// Nothing is held. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Created`].
const CREATED: u8 = 0;

/// Tag for [`Frame::Exists`].
const EXISTS: u8 = 1;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 2;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 4;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::AuthorizerNotFound`].
const AUTHORIZER_NOT_FOUND: u8 = 5;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 3;

/// A tag, then the variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Created(id) => {
                out.extend_from_slice(&[CREATED]);
                serde_json::to_writer(out, id)
            }
            Frame::Exists(id) => {
                out.extend_from_slice(&[EXISTS]);
                serde_json::to_writer(out, id)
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
            Frame::AuthorizerNotFound => {
                out.extend_from_slice(&[AUTHORIZER_NOT_FOUND]);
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
    /// Four ways to fail, and each names which half failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CREATED => serde_json::from_slice(rest).map(Frame::Created).map_err(FrameError::Id),
            EXISTS => serde_json::from_slice(rest).map(Frame::Exists).map_err(FrameError::Id),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            AUTHORIZER_NOT_FOUND => Ok(Frame::AuthorizerNotFound),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A templates create response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's seven.
    UnknownTag(u8),
    /// The id did not parse as a JSON string.
    Id(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("tools templates create response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown tools templates create response frame tag {tag}"),
            FrameError::Id(error) => write!(f, "tools templates create id did not parse: {error}"),
            FrameError::Error(error) => write!(f, "tools templates create error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Id(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
