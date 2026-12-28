//! What a server's response frame carries for a connect.

use std::fmt;

use bytes::Bytes;
use serde::Serialize;

use crate::shared::containers::exec;
use crate::shared::error::Error;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// One answer on a connection: bytes the database said, or the one
/// answer that says why there is no connection.
///
/// A payload leads with one byte saying which — `0` for
/// [`Bytes`](Self::Bytes), `1` for [`NotFound`](Self::NotFound), `2`
/// for [`Forbidden`](Self::Forbidden), `3` for [`Error`](Self::Error).
/// The rules:
///
/// 1. `Bytes` comes zero or more times, in the order the database
///    said them, and the finish follows the last: the session over,
///    by either end. Where they are cut means nothing.
/// 2. `NotFound`, `Forbidden` and `Error` each come alone, with
///    nothing before them, and the finish follows: no connection was
///    made.
/// 3. What fails once the connection is admitted is in the bytes, as
///    Postgres's own `ErrorResponse`: see [`connect`](super::super::super).
///
/// # As JSON
///
/// For a client that prints what the civilization answered: the variant,
/// snake case, over its payload — the bytes in base64,
/// `{"bytes":"…"}`, `{"error":…}` — and a bare variant the string
/// alone — `"not_found"`. The wire is the tag byte and the payload,
/// never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// Bytes of the backend protocol, as the database said them. Tag
    /// `0`.
    Bytes(
        #[serde(serialize_with = "exec::response::base64")]
        #[schemars(with = "String")]
        Bytes,
    ),
    /// What the compartment would be of is not there, and it is on no
    /// record. Tag `1`.
    NotFound,
    /// The account the request is served for holds no grant allowing
    /// it. Tag `2`.
    Forbidden,
    /// A failure before anything was dialled. Tag `3`.
    Error(Error),
}

const BYTES: u8 = 0;
const NOT_FOUND: u8 = 1;
const FORBIDDEN: u8 = 2;
const ERROR: u8 = 3;

impl Encode for Frame {
    /// The ordinary JSON failure, which the error alone can meet.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Bytes(bytes) => {
                out.extend_from_slice(&[BYTES]);
                out.extend_from_slice(bytes);
                Ok(())
            }
            Frame::NotFound => {
                out.extend_from_slice(&[NOT_FOUND]);
                Ok(())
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

/// One answer out of the whole message it arrived in, `bytes`, and its
/// payload: the database's bytes a view of the message, never copied.
pub fn decode(bytes: &Bytes, payload: &[u8]) -> Result<Frame, FrameError> {
    let (tag, rest) = payload.split_first().ok_or(FrameError::Empty)?;
    Ok(match *tag {
        BYTES => Frame::Bytes(bytes.slice_ref(rest)),
        NOT_FOUND => Frame::NotFound,
        FORBIDDEN => Frame::Forbidden,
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
    /// An error whose JSON did not parse.
    Body(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("postgres compartments connect response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown postgres compartments connect response frame tag {tag}"),
            FrameError::Body(error) => write!(f, "postgres compartments connect response did not parse: {error}"),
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
