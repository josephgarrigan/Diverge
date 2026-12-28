//! Grants over agent templates.
//!
//! What a container's program may ask over agent templates, in the
//! shapes [`permission`](crate::shared::permission) states: [`Make`],
//! the actions that bring one into being; [`Over`], the actions over
//! those that exist, reaching all, the templates of the agents that
//! have the tool, those listed, or by tags; and [`Permission`], one
//! grant's worth of either, or of tagging. The civilization's grants over
//! agent templates are made of the same [`Make`] and [`Over`].

mod listed;
mod make;
mod over;
mod permission;
mod within;

pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
pub use within::*;
