//! What the civilization answers a terminal with.

use std::fmt;

use bytes::Bytes;
use serde::Serialize;

use crate::shared::containers::{exec, terminal};
use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// One answer: a frame of the terminal's output, as
/// [`terminal`](crate::shared::containers::terminal) states it — any
/// number of `Stdout`, then exactly one `Exited` or `Signaled` — or
/// exactly one `NotFound`, `Unauthorized` or `Error`, and the finish. As
/// JSON, the bytes of stdout are standard base64.
///
/// # Unauthorized
///
/// [`Unauthorized`](Self::Unauthorized), tag `4`,
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), tag `7`
/// and then the message, and
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), tag `6`
/// and then the error, are answers every endpoint has: the authorizer
/// of whoever the request is served for refused it, saying more or not,
/// or gave no answer,
/// and nothing was done. Each comes alone, with nothing before it,
/// then the finish. Nothing is retried. See
/// [`authorizer`](crate::civilization::authorizer).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// Tag `0`: one read of the terminal — stdout and stderr together.
    Stdout(
        #[serde(serialize_with = "exec::response::base64")]
        #[schemars(with = "String")]
        Bytes,
    ),
    /// Tag `1`: the shell exited, with this code. Last.
    Exited(i32),
    /// Tag `2`: a signal ended it, this one. Last.
    Signaled(i32),
    /// Tag `3`: nothing is an agent by that reference.
    NotFound,
    /// The authorizer refused the request; nothing was done. Tag `4`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `6`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `7`.
    UnauthorizedWithMessage(String),
    /// Tag `5`: no shell started, or the civilization failed: the
    /// container's words, or its own.
    Error(Error),
}

const STDOUT: u8 = 0;
const EXITED: u8 = 1;
const SIGNALED: u8 = 2;
const NOT_FOUND: u8 = 3;
const UNAUTHORIZED: u8 = 4;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 6;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 7;
const ERROR: u8 = 5;

impl From<terminal::output::Owned> for Frame {
    /// The container's frame, as the civilization answers it: its `Error`
    /// the civilization's `Error`.
    fn from(owned: terminal::output::Owned) -> Self {
        match owned {
            terminal::output::Owned::Stdout(bytes) => Frame::Stdout(bytes),
            terminal::output::Owned::Exited(code) => Frame::Exited(code),
            terminal::output::Owned::Signaled(signal) => Frame::Signaled(signal),
            terminal::output::Owned::Error(error) => Frame::Error(error),
        }
    }
}

impl Encode for Frame {
    /// The JSON failure of an exit, a signal or an error.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: a variant is called `Error`.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Stdout(bytes) => {
                out.extend_from_slice(&[STDOUT]);
                out.extend_from_slice(bytes);
                Ok(())
            }
            Frame::Exited(code) => {
                out.extend_from_slice(&[EXITED]);
                serde_json::to_writer(out, code)
            }
            Frame::Signaled(signal) => {
                out.extend_from_slice(&[SIGNALED]);
                serde_json::to_writer(out, signal)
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

/// One answer out of the whole message it arrived in, `bytes`, and its
/// payload: the bytes of stdout a view of the message, never copied.
pub fn decode(bytes: &Bytes, payload: &[u8]) -> Result<Frame, FrameError> {
    let (tag, rest) = payload.split_first().ok_or(FrameError::Empty)?;
    Ok(match *tag {
        STDOUT => Frame::Stdout(bytes.slice_ref(rest)),
        EXITED => Frame::Exited(serde_json::from_slice(rest).map_err(FrameError::Body)?),
        SIGNALED => Frame::Signaled(serde_json::from_slice(rest).map_err(FrameError::Body)?),
        NOT_FOUND => Frame::NotFound,
        UNAUTHORIZED => Frame::Unauthorized,
        UNAUTHORIZED_WITH_ERROR => Frame::UnauthorizedWithError(Error::decode(rest).map_err(FrameError::Body)?),
        UNAUTHORIZED_WITH_MESSAGE => Frame::UnauthorizedWithMessage(serde_json::from_slice(rest).map_err(FrameError::Body)?),
        ERROR => Frame::Error(Error::decode(rest).map_err(FrameError::Body)?),
        tag => return Err(FrameError::UnknownTag(tag)),
    })
}

/// An answer that did not decode.
#[derive(Debug)]
pub enum FrameError {
    /// No tag at all.
    Empty,
    /// A tag no variant is.
    UnknownTag(u8),
    /// An exit, a signal or an error whose JSON did not parse.
    Body(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents terminal response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents terminal response frame tag {tag}"),
            FrameError::Body(error) => write!(f, "agents terminal response did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
