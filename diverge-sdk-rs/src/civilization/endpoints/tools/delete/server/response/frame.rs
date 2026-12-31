//! What a server's response frame carries for a delete.

use serde::Serialize;
use std::borrow::Cow;
use std::fmt;

use crate::civilization::authorizer::Named;
use crate::civilization::key;
use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// A delete's answer: the tool is deleted, no tool is the one named,
/// something has it or names it, or a failure.
///
/// It is one question and one reply, so there is exactly one of these per
/// scope, before the finish that ends it. A payload leads with one byte
/// saying which: `0` for [`Deleted`](Self::Deleted), `1` for
/// [`NotFound`](Self::NotFound), `2` for [`InUse`](Self::InUse), `3` for
/// [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `4` for
/// [`Error`](Self::Error). Only [`InUse`](Self::InUse) and the error carry
/// anything after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound) and [`InUse`](Self::InUse) are ANSWERS:
/// the civilization looked, and no tool of the caller's is the one
/// named, or what is named has it or names it its authorizer, and
/// nothing is retried: the caller has the wrong tool, or asks again once
/// all of them have let it go.
/// An [`Error`](Self::Error) is the absence of an answer: the civilization
/// could not make the change, for whatever reason it knows.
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
    /// The tool is deleted. Tag `0`.
    Deleted,
    /// No tool of the caller's is the one named; nothing changed. Tag `1`.
    NotFound,
    /// The agents here have the tool, by their declaring it or their
    /// records listing it, and the accounts and templates here name it
    /// their authorizer: at least one of either. Nothing changed. Tag
    /// `2`, then
    /// `{"agents":[…],"accounts":[…],"agent_templates":[…],"tool_templates":[…]}`,
    /// each list absent when empty.
    InUse {
        /// The agents that have it, in the order they came to.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        agents: Vec<key::Agent>,
        /// What names it an authorizer: see [`Named`].
        #[serde(flatten)]
        named: Named,
    },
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
    /// The tool is as it was. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Deleted`].
const DELETED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::InUse`].
const IN_USE: u8 = 2;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// What follows the `InUse` tag, as JSON.
#[derive(Serialize, serde::Deserialize)]
struct Having<'a> {
    /// The agents.
    #[serde(default, skip_serializing_if = "<[key::Agent]>::is_empty")]
    agents: Cow<'a, [key::Agent]>,
    /// What names it an authorizer.
    #[serde(flatten)]
    named: Cow<'a, Named>,
}

/// A tag, and what the two answers that carry anything carry, as JSON.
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
            Frame::InUse { agents, named } => {
                out.extend_from_slice(&[IN_USE]);
                serde_json::to_writer(out, &Having { agents: Cow::Borrowed(agents), named: Cow::Borrowed(named) })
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
            IN_USE => serde_json::from_slice::<Having<'_>>(rest)
                .map(|having| Frame::InUse { agents: having.agents.into_owned(), named: having.named.into_owned() })
                .map_err(FrameError::InUse),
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
    /// A tag that is none of this frame's seven.
    UnknownTag(u8),
    /// What has the tool did not parse.
    InUse(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("tools delete response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown tools delete response frame tag {tag}"),
            FrameError::InUse(error) => write!(f, "tools delete, what has the tool did not parse: {error}"),
            FrameError::Error(error) => write!(f, "tools delete error did not parse: {error}"),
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
