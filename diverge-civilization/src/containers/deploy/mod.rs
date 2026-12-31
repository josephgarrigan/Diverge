//! A tool made, and its container deployed.
//!
//! [`made`] is the one way a tool comes to be: found under its owner, or
//! made there, where it may be. [`tool`] is one run of any tool, which
//! every deploy of one comes to: on any connected provider, tried in
//! random order; its limits what its image needs and what its template
//! adds; its compartments of the database the three every container has,
//! less its own where its image's `scope` is `template`; its requests to
//! the civilization put to its template's authorizer. A run, once up, is
//! held and undeployed as [`idle_tool`](crate::containers::idle_tool)
//! states. [`served`] deploys every tool an agent is served that is down,
//! of every kind, all at once: what the agent's start does once its
//! container is up, and what a message does before it is delivered. A
//! tool container has no tools, and is never deployed for.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod made;
mod served;
mod tool;

pub use made::*;
pub use served::*;
pub use tool::*;
