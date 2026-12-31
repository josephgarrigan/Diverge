//! What a client's request frame carries for a civilizations edit.

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};

use crate::civilization::endpoints::civilizations::CivilizationId;
use crate::shared::relay::Relay;

/// Ask the civilization to change a record's description, its address, or
/// both, by its ID: each given replaces the record's; each absent is
/// left. Nothing else of a record changes: what it reaches and as whom
/// is its ID — see [`CivilizationId`] — so reaching another civilization, or as
/// another account, is a delete and an add, with another ID, and its
/// tags change by tag and untag. A request naming any other member
/// does not parse.
///
/// An address changed is where the next connection is dialled. A
/// connection dialled at the one before carries what is open on it to
/// its end, is used for something new only where there is no other,
/// and is closed once nothing is open on it — or at once, where the
/// `max` of the civilization's `connections` leaves no room for another
/// beside it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// The justification for running this command: why it is being run, in
    /// the caller's words. Mostly for the caller's authorizer to read: see
    /// [`authorizer`](crate::civilization::authorizer). Absent, none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
    /// Served by another civilization: see [`Relay`]. Absent, served here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<Relay>,
    /// The record, by its ID.
    pub id: CivilizationId,
    /// The description, in place of the record's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The address, in place of the record's: `host:port`, or a URL
    /// with a scheme of its own. Not checked here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

/// This frame's tag among the scope-opening requests. See the table in
/// [`endpoints`](crate::civilization::endpoints) for the whole allocation.
const TAG: u8 = 131;

/// JSON, as every request of the civilization's is.
impl Encode for Frame {
    /// The ordinary JSON failure. The tag cannot fail.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&[TAG]);
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if *tag != TAG {
            return Err(FrameError::UnexpectedTag(*tag));
        }
        serde_json::from_slice(rest).map_err(FrameError::Body)
    }
}

/// A civilizations edit request frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    UnexpectedTag(u8),
    /// The request did not parse.
    Body(serde_json::Error),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Empty => f.write_str("civilizations edit request frame is empty"),
            FrameError::UnexpectedTag(tag) => write!(f, "expected civilizations edit request tag {TAG}, found {tag}"),
            FrameError::Body(error) => write!(f, "civilizations edit request did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) => Some(error),
            FrameError::Empty | FrameError::UnexpectedTag(_) => None,
        }
    }
}
