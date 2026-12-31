//! What a client's request frame carries for a delete of accounts' logs.

use chrono::{DateTime, Utc};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};
use crate::shared::relay::Relay;

use crate::civilization::endpoints::accounts::Reference;

/// Ask the civilization to delete the oldest entries of accounts' logs, or
/// every entry. The rules:
///
/// 1. **Oldest first, always.** Each log is deleted from its first entry
///    up to, and not including, the first entry past a limit. Nothing is
///    deleted from between two entries that stay, so there is no first
///    entry to name.
/// 2. **Both limits hold**, where both are given; with neither, the whole
///    of each log goes.
/// 3. **What came before the request.** An entry kept once the request
///    was let through stays, this request's own among them: an account
///    that deletes its own log leaves the record that it did.
/// 4. **All or nothing.** Every account's entries go, in one transaction,
///    or none do.
/// 5. **Numbers are never given again.** The next entry of a log is
///    numbered past every one it has held, deleted or not.
/// 6. **A member this request does not name does not decode**, so a limit
///    misnamed is never a log deleted whole.
///
/// A log being read or watched is read and watched on: nothing says that
/// entries of it went.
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
    /// Whose logs: see [`Reference`]. At least one, and one written twice
    /// is one. None at all is an `Error`.
    pub accounts: Vec<Reference>,
    /// The last `logs_index` to delete, inclusive, in each account's own
    /// log; absent, no last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs_index_to: Option<u64>,
    /// The latest `created` to delete, inclusive; absent, no latest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_to: Option<DateTime<Utc>>,
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. The frame layer does not discriminate them —
/// [`ClientFrame::Request`](crate::wire::frame::client::ClientFrame::Request)
/// is one type carrying bytes — so the distinction has to be in the
/// bytes, and each request owns the value that names it.
///
/// See the table in [`endpoints`](crate::civilization::endpoints) for the
/// whole allocation. The values are chosen across modules that do not
/// know about each other, so the table is the only place they can be
/// seen at once.
const TAG: u8 = 195;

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

/// A logs accounts delete request frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    ///
    /// A reader that dispatched on the tag will not see this. One that
    /// assumed which request it held, and was wrong, will — which is
    /// the point of checking a tag rather than skipping it.
    UnexpectedTag(u8),
    /// The request did not parse.
    Body(serde_json::Error),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Empty => f.write_str("logs accounts delete request frame is empty"),
            FrameError::UnexpectedTag(tag) => {
                write!(f, "expected logs accounts delete request tag {TAG}, found {tag}")
            }
            FrameError::Body(error) => {
                write!(f, "logs accounts delete request did not parse: {error}")
            }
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
