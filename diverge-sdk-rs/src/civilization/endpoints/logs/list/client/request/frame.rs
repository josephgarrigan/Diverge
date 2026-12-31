//! What a client's request frame carries for a logs read.

use chrono::{DateTime, Utc};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};
use crate::shared::relay::Relay;

use super::Types;
use crate::civilization::endpoints::logs::Subject;

/// Ask the civilization for a log, narrowed, and perhaps watched.
///
/// The [`Subject`] names whose. Everything else is optional. The spans and the kinds together are the
/// filter, and a request with none of them is the whole log; the count
/// caps what the filter yields. The spans are inclusive at both ends.
/// The civilization applies the spans and the kinds, oldest first, and sends
/// each [`ItemWrapper`] they let through.
///
/// # The last of a log
///
/// `last` begins the read at the last items of the log and not at its
/// first. The rules:
///
/// 1. **It counts what the filter lets through.** The read begins at
///    the `last`-th item, counted from the newest backwards, among
///    those the spans and the kinds let through: an item they rule
///    out is not counted.
/// 2. **As the log stands.** The newest is the log's latest when the
///    request is served, or the item at `logs_index_to` where that is
///    given and the log has reached it.
/// 3. **Oldest first, as ever.** What it begins at is sent in the
///    order of the log. Nothing is sent backwards.
/// 4. **Fewer is all there is.** A filter that lets through fewer
///    than `last` items begins at the first of them: every one is
///    sent. So fewer than `last` items coming back, with
///    `logs_index_to` given, says the start of the log was reached.
/// 5. **A watch goes on from there**, as from any read: the `Watch`
///    follows the history, and an item that lands while the civilization is
///    counting back is sent after it, never left out.
/// 6. **`0` begins past the newest**: no history is sent, and a watch
///    sends what lands from then on.
/// 7. **`count` caps what is sent**, as without `last`, counting from
///    where the read begins.
///
/// # Historical, then live
///
/// The civilization runs the filter over the log as it stands at the request,
/// oldest first, and sends every value. Without `watch` that is the
/// read, and the scope finishes. With `watch` the civilization then runs the
/// same filter over each item as it lands, sends what it yields as it
/// yields it, and keeps the scope open. The civilization marks where the
/// historical read ended and the live one began with one
/// [`Watch`](crate::civilization::endpoints::logs::list::server::response::Frame::Watch),
/// sent once the history is; an item kept as the one gives way to the
/// other is sent once, not twice and not never — that is the civilization's
/// to get right, and the index says whether it did.
///
/// # When a watch ends
///
/// A watch ends on its own only when nothing more can come back: the
/// count is met, or the filter can never match again, which the civilization
/// decides from the spans alone — the kinds never rule an item out
/// before it is seen — and from the fact that the log's indexes and
/// times only go up: a later item never has a smaller `logs_index` or
/// an earlier `created`. So:
///
/// - `count` given: the watch ends once that many values have been
///   sent, and the scope finishes after the last of them.
/// - `logs_index_to` given: the watch ends once the log holds an
///   item whose `logs_index` is `logs_index_to` or greater. That   item
/// is sent first if it matches, and the scope finishes after   it.
/// - `created_to` given: the watch ends once the log holds an item
///   whose `created` is later than `created_to`, or once the   civilization's
/// clock passes `created_to` with no such item — both   mean nothing
/// later can be in the span. An item at the bound is   in the span and
/// is sent first if it matches.
/// - Several given: whichever comes first.
/// - None given: the watch never ends on its own. It ends when
///   the client
/// [cancels](crate::civilization::endpoints::logs::list::client::channel_request::Frame::Cancel),
/// closes the scope, or the subject is deleted.
///
/// Every watch also ends on a cancel, on the subject's deletion, and on
/// an error. `logs_index_from` and `created_from` never end one: an
/// item before them is skipped, and one after can always come.
///
/// [`ItemWrapper`]: crate::civilization::endpoints::logs::Entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    /// Whose log: an agent's or a tool's, or an account's
    /// commands.
    pub of: Subject,
    /// The first `logs_index` to read, inclusive; absent, the log's
    /// first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs_index_from: Option<u64>,
    /// The last `logs_index` to read, inclusive; absent, the log's last
    /// — and, watching, no last at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs_index_to: Option<u64>,
    /// The earliest `created` to read, inclusive; absent, the log's
    /// first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_from: Option<DateTime<Utc>>,
    /// The latest `created` to read, inclusive; absent, the log's last
    /// — and, watching, no last at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_to: Option<DateTime<Utc>>,
    /// Which kinds of item, by their `type`, as this object's own
    /// members: `include`, those listed, or `exclude`, every one but
    /// those listed. See [`Types`]. Neither, every kind; both, the
    /// request does not decode. Flattened, and so a member this
    /// request does not name does not decode either: see [`Types`],
    /// rule 6.
    #[serde(flatten)]
    pub types: Types,
    /// Begin at the last this-many items the filter lets through,
    /// counted from the newest: see "The last of a log" above. Absent,
    /// the read begins at the first the spans hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<u64>,
    /// How many items to send at most, counting what comes back and not
    /// what the filter reads; once that many have been sent the scope
    /// finishes, whether or not more would have matched. `0` sends
    /// nothing and finishes at once. Absent, no cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    /// Whether to watch: `true`, the civilization sends what matches now and
    /// then runs the filter over each item as it lands, until the count
    /// is met, the filter can never match again, a cancel, or the
    /// subject's deletion, with one `Watch` between what matched then
    /// and what lands after; `false` or absent, the civilization sends what
    /// matches now and finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch: Option<bool>,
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
const TAG: u8 = 114;

/// JSON, as the rest of the civilization's requests are.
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

/// A logs list request frame that could not be read.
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
            FrameError::Empty => f.write_str("logs list request frame is empty"),
            FrameError::UnexpectedTag(tag) => {
                write!(f, "expected logs list request tag {TAG}, found {tag}")
            }
            FrameError::Body(error) => {
                write!(f, "logs list request did not parse: {error}")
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
