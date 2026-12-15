//! Every log the daemon keeps: each agent's, what its run said, and
//! each tool's, what the daemon routed into it — kept beside the
//! records.
//!
//! Whose log it is, is a [`Book`]: an agent by its row, its log a
//! directory `<dir>/agents/<id>/`; a tool by its row,
//! `<dir>/tool_logs/<id>/`; and a requester's command
//! log, an account's by its row, `<dir>/accounts/<id>/`, an
//! administrator's by its identity's key, `<dir>/admins/<key>/`. Each log is two files:
//! `log`, one JSON object per line, each an [`Entry`] as the wire
//! sends it; and `index`, sixteen bytes per item — the line's offset
//! and its length, big-endian — so that a read from a `logs_index`
//! seeks rather than scans. Items are numbered from `1` in the order
//! appended, and the number of index entries is the length of the
//! log. [`append`] adds one item, which the caller serializes under
//! the log's live lock — [`Log`](crate::daemon::Log) for an agent's,
//! [`ToolLog`](crate::daemon::ToolLog) for a tool's; [`count`] is the
//! length; [`read`] is a span of items by index; [`matches()`] is a
//! request's filter over one item, the spans aside; [`remove`] is the owner deleted. A log outlives every run
//! and is removed with its owner.
//!
//! An append writes the line and then its index entry, and syncs
//! neither, so a daemon that ends under one leaves the end of either
//! file torn. [`repair`] cuts both back to the last whole item, and
//! [`Tail`] reads a log from its end; both are the
//! [`integrity`](crate::integrity) pass's, run at the daemon's start
//! before anything appends.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod append;
mod book;
mod error;
mod filter;
mod read;
mod remove;
mod tail;

pub use append::*;
pub use book::*;
pub use error::*;
pub use filter::*;
pub use read::*;
pub use remove::*;
pub use tail::*;

/// The bytes one index entry takes: an offset and a length, each a
/// big-endian `u64`.
const ENTRY: u64 = 16;
