//! One user part of a message, and who sent the message.

use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::provider::endpoints::containers::agents::run::server::response::AgenticLoopChunk;

/// One user part the run streamed — a text, an image, an audio, a
/// resource or a resource link of a message that landed — with who
/// sent the message beside it. The part's own members are flattened
/// here, so the item reads as the chunk it is with `sender` added;
/// which message the part belongs to, its own `key` says.
///
/// # The sender
///
/// `sender` is one [`Creator`](crate::civilization::creator::Creator): the
/// client, for a message it sent with
/// [`message`](crate::civilization::endpoints::agents::message); the agent or
/// the tool, for one sent through the civilization. The message request names
/// no sender: the civilization knows who sent from the scope the request
/// arrived on, and keeps it here. Nothing but a user part has a sender.
///
/// # The key
///
/// A part kept here has its `key`, always: the civilization found its sender
/// by it. A user part the run streamed with no key, or under a key of
/// no message enqueued on that run, has no sender to be found, and is
/// kept as any other chunk is, with no `sender` and no `key`. So in a
/// log a user part has both, or neither.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct User {
    /// Who sent the message this part is of: one
    /// [`Creator`](crate::civilization::creator::Creator).
    pub sender: Creator,
    /// The part, as the run streamed it: one of the five `user_*`
    /// chunks, its members beside `sender`.
    #[serde(flatten)]
    pub chunk: AgenticLoopChunk,
}
