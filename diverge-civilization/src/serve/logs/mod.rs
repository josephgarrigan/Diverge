//! The requests over the logs, served: [`list`], a log read and perhaps
//! watched, and [`accounts`], [`agents`] and [`tools`], the logs of each
//! deleted, and [`size`], the disk they take up. What more than one of them fails with is a [`Failure`].

mod failure;

pub use failure::*;

pub mod accounts;
pub mod agents;
pub mod list;
pub mod size;
pub mod tools;

/// How many logs a request has written at once, of those it is about to
/// delete from.
const AT_ONCE: usize = 8;
