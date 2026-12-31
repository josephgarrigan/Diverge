//! What a server's response frame carries for a delete.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;

/// A delete's answer: deleted, or why nothing was.
///
/// A delete is one question and one reply, so there is exactly one of these
/// per scope, before the finish that ends it. A payload leads with one byte
/// saying which — `0` for [`Deleted`](Self::Deleted), `1` for
/// [`InUse`](Self::InUse), `2` for
/// [`PlatformNotHeld`](Self::PlatformNotHeld), `3` for
/// [`NotFound`](Self::NotFound), `4` for
/// [`Unsupported`](Self::Unsupported), `5` for
/// [`Unauthorized`](Self::Unauthorized), `7` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `8` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `6` for
/// [`Error`](Self::Error) — and the rest is the error's JSON for the last,
/// and nothing for the others.
///
/// # All, or nothing
///
/// After [`Deleted`](Self::Deleted) the image is gone, or the
/// platforms named of it are. After every other answer nothing was
/// deleted: the image and every platform the civilization held of it are as
/// they were.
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
/// snake case — `"deleted"`, `"in_use"`, `{"error":…}`. The wire is
/// the tag byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The image is gone from the civilization's Store on the provider, or
    /// the platforms named of it are. Tag `0`.
    Deleted,
    /// A running container runs the image, and nothing was deleted.
    /// Tag `1`.
    InUse,
    /// A platform named is not one the civilization holds of the image
    /// there, and nothing was deleted. Tag `2`.
    PlatformNotHeld,
    /// The provider is none the civilization keeps a record of, or the
    /// civilization owns no image of the digest in its Store there. Tag `3`.
    NotFound,
    /// The provider has no Store, and there was nothing to delete.
    /// Tag `4`.
    Unsupported,
    /// The caller's authorizer refused it. Tag `5`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `7`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `8`.
    UnauthorizedWithMessage(String),
    /// A failure, in the civilization's words or the provider's. Tag `6`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Deleted`].
const DELETED: u8 = 0;

/// Tag for [`Frame::InUse`].
const IN_USE: u8 = 1;

/// Tag for [`Frame::PlatformNotHeld`].
const PLATFORM_NOT_HELD: u8 = 2;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 3;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 4;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 7;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 8;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 6;

/// A tag, then the error's JSON, or nothing.
impl Encode for Frame {
    /// The ordinary JSON failure, from the one variant that has one.
    /// The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        let bare = |out: &mut Writer<'_>, tag: u8| {
            out.extend_from_slice(&[tag]);
            Ok(())
        };
        match self {
            Frame::Deleted => bare(out, DELETED),
            Frame::InUse => bare(out, IN_USE),
            Frame::PlatformNotHeld => bare(out, PLATFORM_NOT_HELD),
            Frame::NotFound => bare(out, NOT_FOUND),
            Frame::Unsupported => bare(out, UNSUPPORTED),
            Frame::Unauthorized => bare(out, UNAUTHORIZED),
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
    /// Three ways to fail, and only one of them is a parse.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            DELETED => Ok(Frame::Deleted),
            IN_USE => Ok(Frame::InUse),
            PLATFORM_NOT_HELD => Ok(Frame::PlatformNotHeld),
            NOT_FOUND => Ok(Frame::NotFound),
            UNSUPPORTED => Ok(Frame::Unsupported),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An images delete response frame that could not be read.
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
            FrameError::Empty => f.write_str("images delete response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown images delete response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "images delete error did not parse: {error}"),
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
