//! Tools: one per tool template and owner, and which agents have
//! each.
//!
//! One table holds every tool. A tool of this daemon is a [`Tool`],
//! read with its template's body and its image's document; another
//! daemon's, which an agent here lists, is a [`RemoteTool`]. Which
//! agents have a tool, and how — declared by a registration, listed on
//! the record — is [`holds`]. Nothing here decides when a tool is
//! removed: see [`reap`](crate::containers::reap).

mod activity;
mod create;
mod delete;
mod load;
mod permissions;
mod remote;
mod row;
mod tags;
mod tool;

pub mod holds;

pub use activity::*;
pub use create::*;
pub use delete::*;
pub use load::*;
pub use permissions::*;
pub use remote::*;
pub use tags::*;
pub use tool::*;
