//! What a client's request frame carries for a delete of agents' logs.

use chrono::{DateTime, Utc};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};
use crate::shared::relay::Relay;

use crate::civilization::reference;

/// Ask the civilization to delete the oldest entries of agents' logs, or
/// every entry. The rules:
///
/// 1. **Oldest first, always.** Each log is deleted from its first entry
///    on, and never past the first entry past a limit, so there is no
///    first entry to name.
/// 2. **Both limits hold**, where both are given; with neither, the whole
///    of each log goes.
/// 3. **What came before the request.** An entry kept once the request
///    was let through stays, this request's own among them: an agent
///    that deletes its own log leaves the record that it did.
/// 4. **What reads as one is never parted.** A log is deleted up to, and
///    not including, the first entry of a block that does not go whole:
///    one that goes on past a limit, or past where the delete stops for
///    another. A block is a tool call with its response; a structured
///    decision with its answers; a text, a reasoning or a refusal, as many
///    entries as it came in; all the parts, one after another, of what one
///    sender said; or any other entry alone. A response or answers are of
///    what they answer only with no `inactive` and no `undeployed` between
///    the two, and are otherwise an entry alone. What is drawn elsewhere
///    or not at all does not end a text or what a sender said: `active`,
///    `inactive`, and a response or answers to what they are a block with.
/// 5. **Nor is one that may still go on.** While the agent has not ceased
///    since, a block stays that is a call or a decision with no answer, or
///    a text or what a sender said with nothing after it. Once it has, an
///    `inactive` or an `undeployed` after the block, it goes as any other.
/// 6. **A run goes whole, or its start stays.** Of the entries up to
///    there, an `active` stays where its `inactive` does not go, and a
///    `deployed` where its `undeployed` does not. At most one of each
///    stays, and goes with its end in a later delete. Nothing else ever
///    stays before an entry that went.
/// 7. **What stays within the limits is counted**, as `skipped`.
/// 8. **All or nothing.** Every agent's entries go, in one transaction,
///    or none do. An agent goes on meanwhile, and its log is written: what
///    is kept there during a delete never fails it, nor waits for it.
/// 9. **Numbers are never given again.** The next entry of a log is
///    numbered past every one it has held, deleted or not, and so is the
///    `id` of its next structured decision.
/// 10. **A member this request does not name does not decode**, so a limit
///     misnamed is never a log deleted whole.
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
    /// Whose logs: see [`reference::Agent`]. At least one, and one written twice
    /// is one. None at all is an `Error`.
    pub agents: Vec<reference::Agent>,
    /// The last `logs_index` to delete, inclusive, in each agent's own
    /// log; absent, no last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs_index_to: Option<u64>,
    /// The latest time to delete, inclusive; absent, no latest. An entry's
    /// time is its `created`, and an error's, counted again, its `latest`.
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
const TAG: u8 = 197;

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

/// A logs agents delete request frame that could not be read.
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
            FrameError::Empty => f.write_str("logs agents delete request frame is empty"),
            FrameError::UnexpectedTag(tag) => {
                write!(f, "expected logs agents delete request tag {TAG}, found {tag}")
            }
            FrameError::Body(error) => {
                write!(f, "logs agents delete request did not parse: {error}")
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
