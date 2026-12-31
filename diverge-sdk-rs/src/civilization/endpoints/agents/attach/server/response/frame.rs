//! What a server's response frame carries for an attach.

use serde::Serialize;
use std::fmt;

use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// An attach's answer: the agent has the tool, no agent is the one
/// named, no template is, the agent's own template lists the tool, or a
/// failure.
///
/// It is one question and one reply, so there is exactly one of these per
/// scope, before the finish that ends it. A payload leads with one byte
/// saying which: `0` for [`Attached`](Self::Attached), `1` for
/// [`NotFound`](Self::NotFound), `2` for
/// [`TemplateNotFound`](Self::TemplateNotFound), `7` for
/// [`InTemplate`](Self::InTemplate), `3` for
/// [`Unauthorized`](Self::Unauthorized), `5` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `6` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `4` for
/// [`Error`](Self::Error). Only the error carries anything after it.
///
/// # Answers, and one failure
///
/// [`NotFound`](Self::NotFound),
/// [`TemplateNotFound`](Self::TemplateNotFound) and
/// [`InTemplate`](Self::InTemplate) are ANSWERS: the
/// civilization looked, and the agent or the template is none it has, or
/// the agent has the tool by its own template, and nothing is retried.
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
    /// The agent has the tool, and its record lists it. Tag `0`.
    Attached,
    /// No agent of the caller's is the one named; nothing changed. Tag `1`.
    NotFound,
    /// No tool template of the civilization's is the one named; nothing
    /// changed. Tag `2`.
    TemplateNotFound,
    /// The agent's own template lists the tool template, so the agent has
    /// the tool and always will; nothing changed. Tag `7`.
    InTemplate,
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
    /// The tool could not be made, exposed or deployed: the agent was not
    /// given it, and never saw it. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Attached`].
const ATTACHED: u8 = 0;

/// Tag for [`Frame::NotFound`].
const NOT_FOUND: u8 = 1;

/// Tag for [`Frame::TemplateNotFound`].
const TEMPLATE_NOT_FOUND: u8 = 2;

/// Tag for [`Frame::InTemplate`].
const IN_TEMPLATE: u8 = 7;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 3;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 5;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 6;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 4;

/// A tag, and — for the error alone — that variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Attached => {
                out.extend_from_slice(&[ATTACHED]);
                Ok(())
            }
            Frame::NotFound => {
                out.extend_from_slice(&[NOT_FOUND]);
                Ok(())
            }
            Frame::TemplateNotFound => {
                out.extend_from_slice(&[TEMPLATE_NOT_FOUND]);
                Ok(())
            }
            Frame::InTemplate => {
                out.extend_from_slice(&[IN_TEMPLATE]);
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
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            ATTACHED => Ok(Frame::Attached),
            NOT_FOUND => Ok(Frame::NotFound),
            TEMPLATE_NOT_FOUND => Ok(Frame::TemplateNotFound),
            IN_TEMPLATE => Ok(Frame::InTemplate),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An attach response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's eight.
    UnknownTag(u8),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents attach response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents attach response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "agents attach error did not parse: {error}"),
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
