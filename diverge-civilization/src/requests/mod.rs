//! Requests pending on the civilization: what their creators' scopes hold.
//!
//! A request is made by a `requests create` scope and lives exactly as
//! long as that scope. Its row is the store's — see
//! [`store::requests`](crate::store::requests) — and what only the
//! scope holds is [`Asking`]'s: the creator's grants at the create,
//! and the way its answer goes back. [`Party`] is who lists and
//! answers.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod asking;
mod party;

pub use asking::*;
pub use party::*;
