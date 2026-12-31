//! What a server's response frame carries for list.

use serde::Serialize;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::error::Error;
use crate::shared::listing::Change;

use crate::civilization::endpoints::civilizations::Civilization;

/// A list's answer: a civilization added, changed or removed, the word that
/// the list is whole, unauthorized, or a failure.
///
/// A list is a stream kept open. First every civilization that matches as the
/// civilization holds it, oldest first, the first `count` of them, each as
/// [`Added`](Self::Added); then exactly one [`Listed`](Self::Listed);
/// then, for the scope's life, a civilization come to match as `Added`, one
/// that matches still and differs from what was last sent as
/// [`Changed`](Self::Changed), one that matches no more as
/// [`Removed`](Self::Removed) — the listing kept as the first `count`
/// that match, so one leaving that window is removed and one entering
/// it added. The finish follows the client's cancel, the client's
/// connection ending, or exactly one [`Error`](Self::Error); or the
/// scope is exactly one [`Unauthorized`](Self::Unauthorized), then the
/// finish. A payload leads with one byte saying which — `0` for
/// `Added`, `1` for `Changed`, `2` for `Removed`, `3` for `Listed`, `4`
/// for `Unauthorized`, `6` for `UnauthorizedWithError`, `7` for
/// `UnauthorizedWithMessage`, `5` for `Error` — and the rest is that variant's
/// own JSON: one [`Civilization`](crate::civilization::endpoints::civilizations::Civilization) for the first three, the
/// error for the last, nothing for the others.
///
/// # A finish with nothing is an answer
///
/// The client cancelled before anything was sent, or the request was
/// not served: a scope that finishes with no response before it is
/// that, not a failure; a listing with nothing that matches is `Listed`
/// at once, and watched. An [`Error`](Self::Error) is a failure: the
/// civilization could not list, for whatever reason it knows. What was sent
/// before the failure precedes the error; nothing follows it.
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
    /// One civilization that matches, as the civilization holds it, listed now and
    /// not before. Tag `0`.
    Added(Civilization),
    /// One civilization listed already, as it is now, differing from what was
    /// last sent. Tag `1`.
    Changed(Civilization),
    /// One civilization listed already, matching no more: as it was last
    /// sent. Tag `2`.
    Removed(Civilization),
    /// Every civilization that matched when the scope opened has been sent.
    /// Tag `3`.
    ///
    /// Carries nothing — the variant is bare. A client that wants the
    /// list once cancels here; one that watches reads on.
    Listed,
    /// The authorizer refused the request; nothing was sent. Tag `4`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `6`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `7`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `5`.
    ///
    /// See [`shared::error::Error`](crate::shared::error::Error) for
    /// why it says so little.
    Error(Error),
}

/// Tag for [`Frame::Added`].
const ADDED: u8 = 0;

/// Tag for [`Frame::Changed`].
const CHANGED: u8 = 1;

/// Tag for [`Frame::Removed`].
const REMOVED: u8 = 2;

/// Tag for [`Frame::Listed`].
const LISTED: u8 = 3;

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
            Frame::Added(item) => {
                out.extend_from_slice(&[ADDED]);
                serde_json::to_writer(out, item)
            }
            Frame::Changed(item) => {
                out.extend_from_slice(&[CHANGED]);
                serde_json::to_writer(out, item)
            }
            Frame::Removed(item) => {
                out.extend_from_slice(&[REMOVED]);
                serde_json::to_writer(out, item)
            }
            Frame::Listed => {
                out.extend_from_slice(&[LISTED]);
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
    /// Four ways to fail, and each names which half failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            ADDED => serde_json::from_slice(rest).map(Frame::Added).map_err(FrameError::Civilization),
            CHANGED => serde_json::from_slice(rest).map(Frame::Changed).map_err(FrameError::Civilization),
            REMOVED => serde_json::from_slice(rest).map(Frame::Removed).map_err(FrameError::Civilization),
            LISTED => Ok(Frame::Listed),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

impl Frame {
    /// What this frame tells a listing — a [`Change`], for
    /// [`Listing::push`](crate::shared::listing::Listing::push) — or
    /// the frame itself where it tells a listing nothing: unauthorized, or a failure,
    /// the answers that end the scope.
    pub fn change(self) -> Result<Change<Civilization>, Frame> {
        match self {
            Frame::Added(item) => Ok(Change::Added(item)),
            Frame::Changed(item) => Ok(Change::Changed(item)),
            Frame::Removed(item) => Ok(Change::Removed(item)),
            Frame::Listed => Ok(Change::Listed),
            other => Err(other),
        }
    }
}

/// Every change has a frame: what a server sends for what its
/// listing tells.
impl From<Change<Civilization>> for Frame {
    fn from(change: Change<Civilization>) -> Frame {
        match change {
            Change::Added(item) => Frame::Added(item),
            Change::Changed(item) => Frame::Changed(item),
            Change::Removed(item) => Frame::Removed(item),
            Change::Listed => Frame::Listed,
        }
    }
}

/// A list response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's eight.
    UnknownTag(u8),
    /// The civilization, added, changed or removed, did not parse.
    Civilization(serde_json::Error),
    /// The error or the message did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("civilizations list response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown civilizations list response frame tag {tag}"),
            FrameError::Civilization(error) => write!(f, "civilizations list civilization did not parse: {error}"),
            FrameError::Error(error) => write!(f, "civilizations list error did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Civilization(error) | FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
