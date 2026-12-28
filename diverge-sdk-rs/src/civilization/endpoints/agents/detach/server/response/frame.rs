//! What a server's response frame carries for a detach.

use serde::Serialize;
use std::fmt;

use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// A detach's answer: every tool is detached, no agent is the one named,
/// the agent is using some of the tools, or a failure.
///
/// It is one question and one reply, so there is exactly one of
/// these per scope, before the finish that ends it. A payload leads
/// with one byte saying which:
/// `0` for [`Detached`](Self::Detached),
/// `1` for [`NotFound`](Self::NotFound),
/// `2` for [`Active`](Self::Active),
/// `3` for [`Forbidden`](Self::Forbidden),
/// `4` for [`Error`](Self::Error).
/// Only [`Active`](Self::Active) and the error carry anything after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound) and [`Active`](Self::Active) are ANSWERS:
/// the civilization looked, and no agent of the caller's is the one
/// named, or the agent has a call or a read unanswered in a tool named,
/// and nothing is retried: the caller waits and asks again.
/// An [`Error`](Self::Error) is the absence of an answer: the civilization
/// could not make the change, for whatever reason it knows.
///
/// # Forbidden
///
/// [`Forbidden`](Self::Forbidden) is an answer every endpoint has: the
/// account the request is served for — the connection's — or the tool
/// the request came from holds no grant allowing
/// what the request asks over what it names, and nothing changed. Where
/// the answer is a stream it comes as an error does: exactly one, with
/// nothing before it, then the finish. Nothing is retried. See
/// [`grant`](crate::civilization::grant).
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
    /// The agent's record lists none of the tools named. Tag `0`.
    Detached,
    /// No agent of the caller's is the one named; nothing changed. Tag `1`.
    NotFound,
    /// The agent has a tool call or a resource read unanswered in the
    /// tools named here; nothing changed. Tag `2`, then
    /// `{"templates":[…]}`.
    Active {
        /// The tools of those asked for that the agent is using, by their
        /// templates' ids: at least one.
        templates: Vec<String>,
    },
    /// The account the request is served for holds no grant allowing
    /// it; nothing changed. Tag `3`.
    Forbidden,
    /// A failure. Tag `4`.
    ///
    /// Every tool is as it was. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Detached`].
const DETACHED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::Active`].
const ACTIVE: u8 = 2;

/// Tag for [`Frame::Forbidden`].
const FORBIDDEN: u8 = 3;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// What follows the `Active` tag, as JSON.
#[derive(Serialize, serde::Deserialize)]
struct Using<T> {
    /// The templates.
    templates: T,
}

/// A tag, and what the two answers that carry anything carry, as JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Detached => {
                out.extend_from_slice(&[DETACHED]);
                Ok(())
            }
            Frame::NotFound => {
                out.extend_from_slice(&[NOT_FOUND]);
                Ok(())
            }
            Frame::Active { templates } => {
                out.extend_from_slice(&[ACTIVE]);
                serde_json::to_writer(out, &Using { templates })
            }
            Frame::Forbidden => {
                out.extend_from_slice(&[FORBIDDEN]);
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
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            DETACHED => Ok(Frame::Detached),
            NOT_FOUND => Ok(Frame::NotFound),
            ACTIVE => serde_json::from_slice::<Using<Vec<String>>>(rest)
                .map(|using| Frame::Active { templates: using.templates })
                .map_err(FrameError::Active),
            FORBIDDEN => Ok(Frame::Forbidden),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A detach response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's five.
    UnknownTag(u8),
    /// The tools in use did not parse.
    Active(serde_json::Error),
    /// The error did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents detach response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents detach response frame tag {tag}"),
            FrameError::Active(error) => write!(f, "agents detach tools in use did not parse: {error}"),
            FrameError::Error(error) => write!(f, "agents detach error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Active(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
