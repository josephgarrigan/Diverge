//! What an agent's create names beside its name.
//!
//! An agent is made of a template. [`Inner`] names it, written once,
//! and the agents create flattens it into its request beside the name,
//! so that its members are the request's own on the wire.

mod inner;

pub use inner::*;
