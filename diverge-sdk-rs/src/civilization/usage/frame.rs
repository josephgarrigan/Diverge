//! What a server's response frame carries for a usage.

use serde::Serialize;
use std::fmt;

use crate::shared::containers::usage::response::Usage;
use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// A usage's answer: the count, or why there is none.
///
/// One question and one reply, so there is exactly one of these per scope,
/// before the finish that ends it. A payload leads with one byte saying
/// which — `0` for [`Usage`](Self::Usage), `1` for
/// [`NotDeployed`](Self::NotDeployed), `2` for
/// [`Unsupported`](Self::Unsupported), `3` for
/// [`NotFound`](Self::NotFound), `4` for
/// [`Unauthorized`](Self::Unauthorized), `6` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `7` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `5` for
/// [`Error`](Self::Error) — and the first and the last carry JSON after it.
/// See [`usage`](crate::civilization::usage) for the rules.
///
/// # As JSON
///
/// For a client that prints what the civilization answered: the variant,
/// snake case, over its payload — `{"usage":{"bytes":…}}`,
/// `{"error":…}` — and a bare variant the string alone —
/// `"not_deployed"`. The wire is the tag byte and the payload, never
/// this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "UsageResponse")]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The count, in bytes, as the provider measured it when it
    /// answered. Tag `0`.
    Usage(Usage),
    /// The thing named is there and has no container running now.
    /// Nothing was started. Tag `1`.
    NotDeployed,
    /// The provider the container runs on does not hold this count
    /// out, by its capabilities; it was not asked. Tag `2`.
    Unsupported,
    /// Nothing of the caller's is the one named. Tag `3`.
    NotFound,
    /// The authorizer refused the request. Tag `4`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `6`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `7`.
    UnauthorizedWithMessage(String),
    /// A failure: the provider's, where it could not take the count,
    /// or the civilization's, where it could not ask. Tag `5`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Usage`].
const USAGE: u8 = 0;

/// Tag for [`Frame::NotDeployed`].
const NOT_DEPLOYED: u8 = 1;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 2;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 3;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 4;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 6;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 7;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 5;

/// A tag, then the variant's own JSON, if it has any.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Usage(usage) => {
                out.extend_from_slice(&[USAGE]);
                serde_json::to_writer(out, usage)
            }
            Frame::NotDeployed => {
                out.extend_from_slice(&[NOT_DEPLOYED]);
                Ok(())
            }
            Frame::Unsupported => {
                out.extend_from_slice(&[UNSUPPORTED]);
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
    /// Four ways to fail, and two of them are JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            USAGE => serde_json::from_slice(rest).map(Frame::Usage).map_err(FrameError::Usage),
            NOT_DEPLOYED => Ok(Frame::NotDeployed),
            UNSUPPORTED => Ok(Frame::Unsupported),
            NOT_FOUND => Ok(Frame::NotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A usage response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's eight.
    UnknownTag(u8),
    /// The count did not parse.
    Usage(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("usage response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown usage response frame tag {tag}"),
            FrameError::Usage(error) => write!(f, "usage did not parse: {error}"),
            FrameError::Error(error) => write!(f, "usage error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Usage(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
