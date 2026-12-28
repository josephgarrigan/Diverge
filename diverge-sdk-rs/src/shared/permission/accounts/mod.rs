//! Grants over accounts.
//!
//! What a container's program may ask over accounts, in the
//! shapes [`permission`](crate::shared::permission) states: [`Make`],
//! the actions that bring one into being; [`Over`], the actions over
//! those that exist, reaching all, those listed, or by tags; and [`Permission`], one grant's
//! worth of either, or of tagging. The civilization's grants over accounts
//! are made of the same [`Make`] and [`Over`].

mod listed;
mod make;
mod over;
mod permission;

pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
