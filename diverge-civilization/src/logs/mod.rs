//! Every log the civilization keeps: each agent's, what its run said, and
//! each tool's, what the civilization routed into it, and each requester's
//! command log, which is an account's — kept in the database, beside the
//! records.
//!
//! Whose log it is, is a [`Book`], which names the owner its rows are
//! under. A row is one [`Entry`]: its number, when it was kept, its
//! item's type, and the item's other members, as [`stored`] makes them. Items are numbered from `1` in
//! the order appended, and no number is given twice: see
//! [`last_number`].
//!
//! A log is written through [`Live`] alone, one item after another
//! under its lock: [`RunLog`](crate::containers::lifecycle::RunLog) is an
//! agent's or a tool's, [`Log`](crate::civilization::Log) a command
//! log's. What the database will not take waits there, in order, and is
//! written once it will: see [`Logs`]. [`put`] is the write itself,
//! which adds one item, or counts an error on the latest item where it
//! is the same error, and [`append`] is that for a log nothing is live
//! beside. [`count`] is the last number given, and [`counts`] that of
//! each of several agents'; [`page`] is the items of a span a [`Filter`] lets through, a
//! page at a time; [`last`] is where the last so many of them begin;
//! [`delete`] is the oldest of several logs gone, by request, and
//! [`remove`] is the owner deleted. [`size`] is the disk every log takes
//! up, and [`size_of`] that of some. A log outlives every run and is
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
mod delete;
mod error;
mod filter;
mod live;
mod number;
mod reach;
mod read;
mod remove;
mod size;
mod stored;

pub use again::*;
pub use append::*;
pub use book::*;
pub use delete::*;
pub use error::*;
pub use filter::*;
pub use live::*;
pub use number::*;
pub use reach::*;
pub use read::*;
pub use remove::*;
pub use size::*;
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
