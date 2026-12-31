//! What a server's response frame carries for a delete.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::civilization::authorizer::Named;
use crate::shared::error::Error;

/// A delete's answer: the agent is deleted, no agent is the one named,
/// the agent is active, a tool it owns is an authorizer, or a failure.
///
/// A delete is one question and one reply, so there is exactly one of these
/// per scope, before the finish that ends it. A payload leads with one byte
/// saying which — `0` for [`Deleted`](Self::Deleted), `1` for
/// [`NotFound`](Self::NotFound), `2` for [`Active`](Self::Active), `3` for
/// [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `7` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `6` for
/// [`InUse`](Self::InUse), `4` for
/// [`Error`](Self::Error) — and only the errors and [`InUse`](Self::InUse) carry
/// anything after it.
///
/// # Four answers, one failure
///
/// [`NotFound`](Self::NotFound) and [`Active`](Self::Active) are
/// ANSWERS: the civilization looked, and either no agent of the caller's
/// is the one named, or one does and a loop is running in it, and in
/// either case nothing was deleted and nothing is retried — the
/// caller has the wrong name, or waits for the loop to end and asks
/// again. [`InUse`](Self::InUse) is one too: what is named lets the
/// tool go first. An [`Error`](Self::Error) is the absence of an answer: the
/// civilization could not delete the agent, for whatever reason it knows,
/// and the agent is as it was.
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
    /// The agent is deleted: its container stopped, its name free, the
    /// tools it owned gone, and with them the tool templates that named
    /// one their authorizer.
    /// Tag `0`.
    Deleted,
    /// No agent of the caller's is the one named; nothing was deleted.
    /// Tag `1`.
    NotFound,
    /// The agent is active — a loop is running in it, or an exchange
    /// is in flight for it — or a tool that would go with it is, a call
    /// or a read that tool was asked still unanswered; it was left
    /// as it is, and nothing was deleted. Tag `2`.
    Active,
    /// The accounts and templates here name a tool that would go with
    /// the agent their authorizer, and would stay; nothing was
    /// deleted. A tool template that is the agent's alone is never among
    /// them: it goes with the agent. Tag `6`, then
    /// `{"accounts":[…],"agent_templates":[…],"tool_templates":[…]}`,
    /// each list absent when empty. See
    /// [`authorizer`](crate::civilization::authorizer).
    InUse(Named),
    /// The authorizer refused the request; nothing changed. Tag `3`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `5`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `7`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `4`.
    ///
    /// The agent is as it was. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Deleted`].
const DELETED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::Active`].
const ACTIVE: u8 = 2;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 7;

/// Tag for [`Frame::InUse`].
const IN_USE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// A tag, and — for the error alone — that variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The three bare answers cannot fail.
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
            Frame::Active => {
                out.extend_from_slice(&[ACTIVE]);
                Ok(())
            }
            Frame::InUse(named) => {
                out.extend_from_slice(&[IN_USE]);
                serde_json::to_writer(out, named)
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
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            DELETED => Ok(Frame::Deleted),
            NOT_FOUND => Ok(Frame::NotFound),
            ACTIVE => Ok(Frame::Active),
            IN_USE => serde_json::from_slice(rest).map(Frame::InUse).map_err(FrameError::InUse),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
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
    /// A tag that is none of this frame's eight.
    UnknownTag(u8),
    /// What names a tool of the agent's did not parse.
    InUse(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents delete response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents delete response frame tag {tag}"),
            FrameError::InUse(error) => write!(f, "agents delete, what names a tool of the agent did not parse: {error}"),
            FrameError::Error(error) => write!(f, "agents delete error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::InUse(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
