//! What a server's response frame carries for a size of logs.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;
use crate::civilization::endpoints::logs::Subject;

/// A size's answer: the bytes, some of those named are none,
/// unauthorized, or a failure.
///
/// A size is one question and one reply, so there is exactly one of these
/// per scope, before the finish that ends it. A payload leads with one byte
/// saying which — `0` for [`Bytes`](Self::Bytes), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`Unauthorized`](Self::Unauthorized), `4` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `5` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `3` for
/// [`Error`](Self::Error) — and only [`Unauthorized`](Self::Unauthorized)
/// carries nothing after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound) is an ANSWER: the civilization looked, and it
/// has none of those it names; no size is given of the others. An
/// [`Error`](Self::Error) is the absence of an answer: the civilization could
/// not tell, for whatever reason it knows.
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
/// snake case, over its payload — `{"bytes":…}`, `{"error":…}` — and
/// a bare variant the string alone — `"unauthorized"`. The wire is the
/// tag byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// How many bytes, of all the logs asked of together. Tag `0`, then
    /// the number.
    Bytes(u64),
    /// Some of those named are none the civilization has. Tag `1`, then
    /// `{"of":[…]}`.
    NotFound {
        /// Those that are none, as they were named: at least one.
        of: Vec<Subject>,
    },
    /// The authorizer refused the request. Tag `2`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through. The error says why. Tag `4`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more.
    /// Its message, as it wrote it. Tag `5`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `3`.
    ///
    /// See
    /// [`shared::error::Error`](crate::shared::error::Error) for why it
    /// says so little.
    Error(Error),
}

/// Tag for [`Frame::Bytes`].
const BYTES: u8 = 0;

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

/// What follows the `NotFound` tag, as JSON.
#[derive(Serialize, serde::Deserialize)]
struct NotFound<T> {
    /// Those that are none.
    of: T,
}

/// A tag, and what the answers that carry anything carry, as JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answer cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Bytes(bytes) => {
                out.extend_from_slice(&[BYTES]);
                serde_json::to_writer(out, bytes)
            }
            Frame::NotFound { of } => {
                out.extend_from_slice(&[NOT_FOUND]);
                serde_json::to_writer(out, &NotFound { of })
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
    /// Several ways to fail, and each names what failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            BYTES => serde_json::from_slice(rest).map(Frame::Bytes).map_err(FrameError::Bytes),
            NOT_FOUND => serde_json::from_slice::<NotFound<Vec<Subject>>>(rest)
                .map(|none| Frame::NotFound { of: none.of })
                .map_err(FrameError::NotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A size response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's six.
    UnknownTag(u8),
    /// The bytes did not parse.
    Bytes(serde_json::Error),
    /// Those that are none did not parse.
    NotFound(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("logs size response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown logs size response frame tag {tag}"),
            FrameError::Bytes(error) => write!(f, "logs size bytes did not parse: {error}"),
            FrameError::NotFound(error) => write!(f, "logs size those that are none did not parse: {error}"),
            FrameError::Error(error) => write!(f, "logs size error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Bytes(error) | FrameError::NotFound(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
