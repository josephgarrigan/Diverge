//! An agent or a tool named once and for all, and by nothing else: what
//! a list's filter names one by, and an
//! [`authorizer`](crate::civilization::authorizer).
//!
//! These are the [`key`](super) forms less the name: a name is optional
//! and may be given again, and what is named here must never come to
//! mean another thing by one being renamed. A member that is none of
//! theirs does not decode.

mod agent;
mod owner;
mod tool;

pub use agent::*;
pub use owner::*;
pub use tool::*;
