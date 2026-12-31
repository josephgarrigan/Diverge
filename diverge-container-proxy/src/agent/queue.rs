//! What the queue holds, and what the server's channels say to it.

use diverge_sdk::shared::containers::enqueue;
use diverge_sdk::shared::containers::enqueue::request::Item;
use diverge_sdk::shared::error::Error;
use tokio::sync::oneshot;

use crate::program::Failed;

/// What became of a batch, every message in it alike, as the server's
/// enqueue channel is answered.
pub enum Fate {
    /// The agent's program has it: the `/run` it started answered
    /// `2xx`, or the `/enqueue` that carried it to the run in flight
    /// answered `204` — a chat run's or the program's own for chat, a
    /// decision's for a structured decision.
    Delivered,
    /// The agent's server refused it, or no loop could start on it:
    /// its own words.
    Error(Error),
    /// The same, with an error over the limit.
    TooLarge,
}

impl From<Failed> for Fate {
    fn from(failed: Failed) -> Self {
        match failed {
            Failed::Error(error) => Fate::Error(error),
            Failed::TooLarge => Fate::TooLarge,
        }
    }
}

impl From<Fate> for enqueue::response::Frame {
    fn from(fate: Fate) -> Self {
        match fate {
            Fate::Delivered => enqueue::response::Frame::Delivered,
            Fate::Error(error) => enqueue::response::Frame::Error(error),
            Fate::TooLarge => enqueue::response::Frame::TooLarge,
        }
    }
}

/// One batch in the queue — what one enqueue channel carried: chat
/// messages, or one structured decision — and where its fate goes.
pub struct Batch {
    /// What the channel carried: a batch of chat messages, in order,
    /// each under the caller's key, which its user parts carry back;
    /// or one structured decision, under its key.
    pub item: Item,
    /// The enqueue channel waiting for the fate. A receiver that is
    /// gone is a server that left, and a fate nobody hears.
    pub fate: oneshot::Sender<Fate>,
}

impl Batch {
    /// Whether the batch is a structured decision: what is handed
    /// over alone — by a `/run` of its own, or by `/enqueue` to a run a
    /// decision started — and joins no other run.
    pub fn is_decision(&self) -> bool {
        matches!(self.item, Item::StructuredDecisions(_))
    }
}

/// What a server's channel asks of the driver.
pub enum Cmd {
    /// A batch for the agent, and its index among the server's
    /// enqueues: the order the driver queues the batches in, whatever
    /// order they reach it in.
    Enqueue(u64, Batch),
    /// The program asked for a run of its own: `POST /autonomous`.
    Autonomous,
}
