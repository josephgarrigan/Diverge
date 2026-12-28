//! Grants over remote civilizations.
//!
//! The remote civilizations are the civilization's records of them, each one account
//! of ours on another civilization. What a container's program may ask
//! over them, in the shapes [`permission`](crate::shared::permission)
//! states: [`Make`], the action that records one; [`Over`], the actions
//! over the records — reading, changing, deleting, and using the
//! civilization one reaches, to relay to it or to have an agent list a tool
//! of its — reaching all, those listed, or by tags; and
//! [`Permission`], one grant's worth of either, or of tagging.

mod listed;
mod make;
mod over;
mod permission;

pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
