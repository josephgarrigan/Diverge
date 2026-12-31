//! What a client's request frame carries for a civilizations add.

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use crate::shared::Identity;
use crate::shared::relay::Relay;

/// Ask the civilization to record a remote civilization, the account of ours it is
/// reached as, and the address it is dialled at. The record's ID is
/// the hash of the two identities — see
/// [`CivilizationId::of`](crate::civilization::endpoints::civilizations::CivilizationId::of) —
/// and the answer carries it. A record of that ID already there is
/// answered with it and left as it is, its address with it: an
/// address is changed by an edit. The civilization dials the address from
/// the moment the record is kept, and keeps connections to it open
/// for whatever uses the record: the answer waits for none.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Frame {
    /// The justification for running this command: why it is being run, in
    /// the caller's words. Mostly for the caller's authorizer to read: see
    /// [`authorizer`](crate::civilization::authorizer). Absent, none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
    /// Served by another civilization: see [`Relay`]. Absent, served here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<Relay>,
    /// What it is, in the caller's words. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The remote civilization, by the identity it answers a handshake as.
    pub civilization: Identity,
    /// The identity this civilization presents to it, one of the host's,
    /// from whatever issuer: it need not be the remote's.
    pub identity: Identity,
    /// Where the remote is dialled: `host:port`, or a URL with a
    /// scheme of its own. Required, and not checked here: see the
    /// rules of [`civilizations`](crate::civilization::endpoints::civilizations).
    pub address: String,
    /// The tags to put on it. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// This frame's tag among the scope-opening requests. See the table in
/// [`endpoints`](crate::civilization::endpoints) for the whole allocation.
const TAG: u8 = 130;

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

/// A civilizations add request frame that could not be read.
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
            FrameError::Empty => f.write_str("civilizations add request frame is empty"),
            FrameError::UnexpectedTag(tag) => write!(f, "expected civilizations add request tag {TAG}, found {tag}"),
            FrameError::Body(error) => write!(f, "civilizations add request did not parse: {error}"),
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
