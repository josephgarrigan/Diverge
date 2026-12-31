//! Logs: what the civilization keeps of an agent, a tool or an account.
//!
//! Each has a log of its own, and a log is its owner's alone: an agent's
//! is [`agent_log`](crate::civilization::agent_log),
//! what its run streamed; a tool's is [`tool_log`](crate::civilization::tool_log), every
//! call and read routed into it; an account's is [`command_log`](crate::civilization::command_log),
//! every request it put to the civilization. Two logs may each tell of
//! one exchange, a message sent and a message received, and neither
//! refers to the other.
//!
//! [`list`] reads a log, narrowed, and perhaps watches it: whose it is,
//! is its [`Subject`], and each item it sends is an [`Entry`].
//! [`accounts`] deletes accounts' logs, [`agents`] agents' and [`tools`]
//! tools', each from the oldest entry on. [`size`] is how much disk logs
//! take up, some of them or all.
//!
//! A log is kept until a request deletes it, or its owner is deleted.
//! What a request deletes is always the oldest of it, so a log is whole
//! from its first entry on, whatever that one's `logs_index` is, but for
//! the start of a run that is not over, which stays before a gap; and its
//! numbers are never given again while its owner is.

mod entry;
mod subject;

pub use entry::*;
pub use subject::*;

pub mod accounts;
pub mod agents;
pub mod list;
pub mod size;
pub mod tools;
