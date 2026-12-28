//! What one run is asked.

use serde::{Deserialize, Serialize};

use crate::shared::containers::enqueue::request::{Item, Message};
use crate::shared::containers::structured_decisions::Decision;

/// Start one run: on chat messages, on one structured decision, or on
/// nothing, the program's own. Tagged by `type`, snake case; the first
/// two are the [`Item`] an enqueue carries, as it carries them:
///
/// - `{"type":"chat","messages":[…]}` — one loop on these messages.
///   The arguments are not here: they were registered once, and they
///   never change. The messages are each loop's, because a container
///   runs loops one after another — each resuming the conversation the
///   last one left — and every one is asked something: one or more
///   messages, in the order their batches carried them, each under the
///   key its enqueue carried. The program joins them into ONE user
///   turn — the content of every message, in order — and yields each
///   message's user parts, under its own key, in order, as the
///   stream's first chunks, before anything else it says.
/// - `{"type":"structured_decisions","key":…,"content":[…],"questions":[…]}`
///   — one decision, the run's first. The program yields it back as
///   the stream's first chunk, one `user_structured_decisions` under
///   its key, and says its answers in one
///   `structured_decisions_response` carrying the same key. Further
///   decisions are enqueued onto such a run, and chat never is: each
///   is echoed and answered under its own key, as the first, several
///   at once where the program can and in any order. The run's last
///   look ends the stream once nothing is queued, as a chat run's
///   does.
/// - `{"type":"autonomous"}` — one loop on nothing it was given: a run
///   the program asked for itself, by
///   [`autonomous`](crate::container_proxy::inside::Client::autonomous). The program
///   works from its own state, says what it does as any loop does,
///   and ends the stream when it is done. Messages that arrive while
///   it runs are enqueued onto it, as onto a chat run.
///
/// A program that cannot take what it is asked — a block of a kind it
/// does not take, a structured decision where its image declares
/// none — answers a `4xx`, in its own words, and the proxy answers
/// everything the run was to take with them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Chat: a batch of messages, in order, each under its key.
    Chat {
        /// The batch's messages, in order.
        messages: Vec<Message>,
    },
    /// One structured decision: see [`Decision`].
    StructuredDecisions(Decision),
    /// Nothing given: the program's own run.
    Autonomous,
}

/// What the queue hands over is a run's first two kinds, as it is.
impl From<Item> for Request {
    fn from(item: Item) -> Self {
        match item {
            Item::Chat { messages } => Request::Chat { messages },
            Item::StructuredDecisions(decision) => Request::StructuredDecisions(decision),
        }
    }
}
