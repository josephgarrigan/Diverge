//! What a server's response frame carries for an expose url.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// The base URL of one identity, as the provider answers it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Url {
    /// The base URL: an absolute `http` or `https` URL that does not
    /// end with `/` and has no query and no fragment.
    pub url: String,
}

/// An expose url's answer: the base URL, or the refusal.
///
/// A payload leads with one byte saying which — `0` for
/// [`Url`](Self::Url), `1` for [`Unsupported`](Self::Unsupported) —
/// and the rest is the [`Url`] as JSON, or nothing for `Unsupported`.
///
/// | the scope | means |
/// |-----------|-------|
/// | a URL, then a finish | the base URL of the caller's identity |
/// | unsupported, then a finish | the provider does not expose |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Frame {
    /// The base URL of the identity the connection is authorized
    /// under. Tag `0`.
    Url(Url),
    /// Refused: the provider does not state the
    /// [`expose`](crate::provider::endpoints::info::server::response::Capabilities::expose)
    /// capability. Tag `1`.
    ///
    /// Carries nothing. Sent first and alone, and the finish follows
    /// it.
    Unsupported,
}

/// Tag for [`Frame::Url`].
const URL: u8 = 0;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 1;

impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Url(url) => {
                out.extend_from_slice(&[URL]);
                serde_json::to_writer(out, url)
            }
            Frame::Unsupported => {
                out.extend_from_slice(&[UNSUPPORTED]);
                Ok(())
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            URL => crate::wire::decode::json(rest).map(Frame::Url).map_err(FrameError::Url),
            UNSUPPORTED => Ok(Frame::Unsupported),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An expose url response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is neither of this frame's two.
    UnknownTag(u8),
    /// The URL did not parse.
    Url(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("expose url response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown expose url response frame tag {tag}"),
            FrameError::Url(error) => write!(f, "expose url base URL did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Url(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
