//! Grants over agents.
//!
//! What a container's program may ask over agents, in the
//! shapes [`permission`](crate::shared::permission) states: [`Make`],
//! the actions that bring one into being; [`Over`], the actions over
//! those that exist, reaching as far as [`Within`] says — every
//! agent, the agents that have the tool, the agent itself, those
//! never active, the agents
//! listed by [`Key`], or by tags; and [`Permission`], one
//! grant's worth of either, or of tagging. The civilization's grants over
//! agents are made of the same [`Make`] and [`Over`], and reach by a
//! filter: the words `attached` and `self` and the list of agents are
//! declared grants', here, and no role's.

mod key;
mod listed;
mod make;
mod over;
mod permission;
mod within;

pub use key::*;
pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
pub use within::*;
