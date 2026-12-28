//! Grants over tool templates.
//!
//! What a container's program may ask over tool templates, in the
//! shapes [`permission`](crate::shared::permission) states: [`Make`],
//! the actions that bring one into being; [`Over`], the actions over
//! those that exist, reaching all, the templates of the tools the
//! agent has, those listed, or by tags; [`Attach`], the actions that
//! give an agent the tool made from one, and take it, reaching the
//! templates and the agents both; and [`Permission`], one grant's
//! worth of any of them, or of tagging. The civilization's grants over tool
//! templates are made of the same [`Make`], [`Over`] and [`Attach`].

mod attach;
mod listed;
mod make;
mod over;
mod permission;
mod within;

pub use attach::*;
pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
pub use within::*;
