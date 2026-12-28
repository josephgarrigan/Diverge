//! The requests pending: one row each, for as long as its creator's
//! scope is open. [`insert`] is the create; [`all`] and [`by_id`] are
//! what a list and an answer read; [`take`] is the one place an answer
//! is taken — the row deleted and handed back, so two answers at once
//! are one row taken and one none; [`delete`] is the creator's scope
//! ending; [`clear`] is the start, when no scope is open.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod pending;
mod write;

pub use pending::*;
pub use write::*;
