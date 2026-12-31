//! The requests over agents, served: the ten over the records and
//! the run — [`create`], [`get`], [`list`], [`rename`],
//! [`attach`], [`detach`], [`delete`], [`tag`], [`untag`], [`message`] — an agent's log being read by the
//! [`logs`](crate::serve::logs) family — the four over the
//! container's files — [`download`], [`upload`], [`transfer`],
//! [`filetree`] — and [`templates`], what agents are made from. What an agent is doing now is
//! [`state`]; what is attached to one is [`tools_of`]; and
//! [`Failure`] is why a handler could not answer, the store or the
//! log.

mod active;
mod failure;

pub use active::*;
pub use failure::*;

pub mod attach;
pub mod connect;
pub mod create;
pub mod delete;
pub mod detach;
pub mod download;
pub mod exec;
pub mod filetree;
pub mod get;
pub mod list;
pub mod message;
pub mod rename;
pub mod tag;
pub mod templates;
pub mod terminal;
pub mod transfer;
pub mod untag;
pub mod upload;
pub mod usage;
