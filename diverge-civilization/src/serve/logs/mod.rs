//! Reading a log, and watching it: the one `logs` endpoint.
//!
//! The request names its subject — an agent, a tool or an account.
//! [`handle`] judges the request by that subject's own
//! family's `logs` grant, finds whose log it is and subscribes to it;
//! [`send`] then runs the filter over the log as it stands, oldest
//! first, one frame per item, and — watching — over each item as it
//! lands, until nothing more can come. The rules:
//!
//! 1. Every item is sent once: the historical read ends at an index,
//!    and the watch begins at the next. The endpoint subscribes before
//!    the first read, so an append between the read and the wait is not
//!    missed.
//! 2. The scope's sending ends when the count is met, when the log
//!    reaches `logs_index_to`, when the clock passes `created_to`, when the client cancels, or when
//!    the log's owner is deleted — its live sender gone.
//! 3. Without `watch`, the sending ends after the historical read.
//! 4. Every item goes out wrapped in its subject's kind.
//! 5. Watching, once the history is sent and the watch goes on,
//!    exactly one `Watch` goes out before any live item; a watch that
//!    ends with the history sends none.
//! 6. With `last`, the historical read begins at the last that many
//!    items the filter lets through, as the log stood when the civilization
//!    looked, found by counting back from its end — or from
//!    `logs_index_to` — before anything is sent; the read then goes
//!    forward from there as any does, through the log's end, so an
//!    item that landed meanwhile is sent after them. A cancel
//!    before the read ends the scope with nothing sent.
//! 7. Watching, the latest error sent is sent again, whole, each time
//!    it is counted, before anything kept after it — see
//!    [Repeats](diverge_sdk::civilization::agent_log::Error#repeats) and
//!    [`Again`](crate::logs::Again) — and counts toward no `count`. It
//!    is the one exception to rule 1.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod failure;
mod handle;
mod send;

pub use failure::*;
pub use handle::*;
pub use send::*;
