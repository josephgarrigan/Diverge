//! What an agent or a tool is, once and for all: how one list item
//! points at another.
//!
//! A name is optional and may be given again once its holder is
//! deleted, so nothing that has to keep pointing at an agent points by
//! name. An [`Agent`] is its template and its index, with its name
//! beside, when it has one, for a reader. A [`Tool`] is its template
//! and its [`Owner`] — the agent, nobody in particular, or another
//! civilization — and has no name. The agents list names an agent's tools
//! this way and the tools list a tool's agents, and a
//! [`creator`](crate::civilization::creator) names a maker the same way.
//! [`exact`] is the same less the name.

mod agent;
mod owner;
mod tool;

pub mod exact;

pub use agent::*;
pub use owner::*;
pub use tool::*;
