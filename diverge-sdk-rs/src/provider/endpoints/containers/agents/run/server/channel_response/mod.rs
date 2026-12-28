//! The answers a provider sends on the channels a caller opened.
//!
//! [`filetree`] is the container's tree, [`read`] a file's bytes,
//! [`write_path`] whether one landed, [`transfer`] whether one landed
//! in another container, [`postgres`] what the
//! container wrote on a database connection, [`civilization`] what its
//! program sent on a civilization connection. [`enqueue`] is the fate of what a caller
//! sent the agent — the family's own, an alias of the shape
//! [`shared::containers`](crate::shared::containers) defines.
//! What the agent says is not here: it rides the scope's own main
//! stream, [`response`](super::response).

pub mod civilization;
pub mod enqueue;
pub mod exec;
pub mod filetree;
pub mod postgres;
pub mod read;
pub mod transfer;
pub mod write_path;
