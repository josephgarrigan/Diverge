//! The six requests over tool templates, served.
//!
//! One handler per request, each the shape [`serve`](crate::serve)
//! states. Whether some tool is made from a template, or some agent
//! template lists it — what a delete answers `InUse` for and a filter
//! asks as `in_use` — is [`in_use`].

mod in_use;

pub use in_use::*;

pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;
