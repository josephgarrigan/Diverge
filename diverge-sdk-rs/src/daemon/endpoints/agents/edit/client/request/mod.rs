//! Edit request data.
//!
//! What a caller hands the daemon to change an agent: which agent, and
//! the [`Patch`](crate::daemon::patch::Patch) to its [`Editable`]
//! members — its name, its own provider, its own mounts.

mod editable;
mod frame;
mod listing;

pub use editable::*;
pub use frame::*;
pub use listing::*;
