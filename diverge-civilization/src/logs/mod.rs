//! Every log the civilization keeps: each agent's, what its run said, and
//! each tool's, what the civilization routed into it, and each requester's
//! command log, which is an account's — kept in the database, beside the
//! records.
//!
//! Whose log it is, is a [`Book`], which names the owner its rows are
//! under. A row is one [`Entry`]: its number, when it was kept, its
//! item's type, and the item's other members, as [`stored`] makes them. Items are numbered from `1` in
//! the order appended, so the latest's number is the length of the log.
//!
//! [`append`] adds one item, which the caller serializes under the log's
//! live lock — [`RunLog`](crate::containers::lifecycle::RunLog) for an
//! agent's or a tool's, [`Log`](crate::civilization::Log) for a command
//! log's — or counts an error on the latest item where it is the same
//! error. [`count`] is the length, and [`counts`] every one of several
//! agents'; [`page`] is the items of a span a [`Filter`] lets through, a
//! page at a time; [`last`] is where the last so many of them begin;
//! [`remove`] is the owner deleted. A log outlives every run and is
//! removed with its owner.
//!
//! An append or a count is one statement and whole: a civilization that
//! ends under one leaves the entry kept or not kept, and nothing torn.
//! What it does leave is a run never closed, or the log of an owner that
//! is gone, which the [`integrity`](crate::integrity) pass mends at the
//! next start.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod again;
mod append;
mod book;
mod error;
mod filter;
mod read;
mod remove;
mod stored;

pub use again::*;
pub use append::*;
pub use book::*;
pub use error::*;
pub use filter::*;
pub use read::*;
pub use remove::*;
pub use stored::*;

/// A `logs_index` as the database holds one. One past what it can hold
/// is past every log's end, and is the most it holds.
fn signed(index: u64) -> i32 {
    i32::try_from(index).unwrap_or(i32::MAX)
}

/// A `logs_index` as the database holds it, read back; none is
/// negative.
fn unsigned(index: i32) -> u64 {
    u64::try_from(index).unwrap_or(0)
}
