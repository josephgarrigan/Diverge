//! What a server's response frame carries on the civilization's read scope's
//! main stream.

use serde::Serialize;
use std::fmt;

use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// Held, or not found, unauthorized, or the word that the civilization could
/// not: the answer to the scope's request, which is the question
/// whether the civilization can supply the image.
///
/// Exactly one of `Held`, `NotFound`, `Unauthorized` and `Error` is the
/// FIRST response on channel `0`. A payload leads with one byte saying
/// which — `0` for [`Held`](Self::Held), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `3` for
/// [`Error`](Self::Error), `4` for [`Settled`](Self::Settled) — and the
/// rest is the platforms' JSON for `Held`, the error's JSON for `Error`,
/// and nothing for the other three.
///
/// # A held scope's main stream
///
/// One or more `Held`, then exactly one `Settled`, then nothing until
/// the finish. The rules:
///
/// 1. **Each held is what one source added.** The civilization asks every
///    source at once. As each answers, the platforms it can supply
///    that the request wants and that no earlier `Held` on this scope
///    carried are sent in one `Held`; a source that adds none is let
///    go and sends nothing. So with `a`, `b` and `c` wanted, a source
///    holding `a` and `b` and a later one holding `b` and `c` are
///    `Held` of `a` and `b`, then `Held` of `c`.
/// 2. **Never a platform not wanted, never one twice.** The platforms
///    of every `Held` on a scope are distinct, and each is one the
///    request named. A request that named none wants any: its one
///    `Held` carries every platform the first source can supply.
/// 3. **Settled, once.** The civilization stops looking when every platform
///    wanted has been sent, when every source has answered, or when
///    the caller says [`Enough`](crate::provider::endpoints::images::read::client::channel_request::Frame::Enough);
///    it then sends `Settled`, and sends no `Held` after it.
/// 4. **Asked on from the first held.** The scope answers channels as
///    soon as its first `Held` is sent, through the sources kept so
///    far.
///
/// | the scope | means |
/// |-----------|-------|
/// | [`Held`](Self::Held), and stays open | a source the civilization asked can supply these platforms of the image, and the civilization answers every ask the caller opens on its channel through the sources it keeps |
/// | [`NotFound`](Self::NotFound), then a finish | no source it asked can supply any platform wanted; no ask is answered |
/// | [`Unauthorized`](Self::Unauthorized), then a finish | the account holds neither `read` over a provider nor `relay` over a civilization; nothing was asked |
/// | an [`Error`](Self::Error), then a finish | it could not look; no ask is answered |
///
/// # Unauthorized
///
/// [`Unauthorized`](Self::Unauthorized), tag `2`,
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), tag `6`
/// and then the message, and
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), tag `5`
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
/// snake case — `{"held":{"platforms":[…]}}`, `"settled"`,
/// `{"error":…}`. The wire is the tag byte and the payload, never
/// this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// A source can supply these platforms of the image, and the
    /// civilization serves the scope through it. Tag `0`, then the platforms
    /// as a JSON array of strings.
    Held {
        /// The platforms this source added: wanted, and carried by no
        /// earlier held on the scope.
        platforms: Vec<String>,
    },
    /// No source the civilization asked can. Tag `1`.
    NotFound,
    /// The authorizer refused the request; nothing was asked. Tag `2`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `5`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `6`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `3`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
    /// The civilization looks no further, and no held follows. Tag `4`.
    Settled,
}

/// Tag for [`Frame::Held`].
const HELD: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 2;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 3;

/// Tag for [`Frame::Settled`].
const SETTLED: u8 = 4;

/// A tag, then the error's JSON, or nothing.
impl Encode for Frame {
    /// The ordinary JSON failure, from the one variant that has one.
    /// The tag cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Held { platforms } => {
                out.extend_from_slice(&[HELD]);
                serde_json::to_writer(out, platforms)
            }
            Frame::Settled => {
                out.extend_from_slice(&[SETTLED]);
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
    /// Three ways to fail, and only one of them is a parse.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            HELD => serde_json::from_slice(rest).map(|platforms| Frame::Held { platforms }).map_err(FrameError::Platforms),
            SETTLED => Ok(Frame::Settled),
            NOT_FOUND => Ok(Frame::NotFound),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An images read response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's seven.
    UnknownTag(u8),
    /// The error or the message did not parse.
    Error(serde_json::Error),
    /// The platforms of a held did not parse.
    Platforms(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("images read response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown images read response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "images read error did not parse: {error}"),
            FrameError::Platforms(error) => write!(f, "images read platforms did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Error(error) | FrameError::Platforms(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
