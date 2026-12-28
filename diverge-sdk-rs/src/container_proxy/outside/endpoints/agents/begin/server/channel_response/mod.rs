//! The answers the proxy sends on the channels the server opened.
//!
//! [`civilization`] is what the program sent on a civilization connection,
//! [`postgres`] is what the container's driver wrote on a database
//! connection. [`enqueue`] is the fate of
//! what the server sent the agent — the family's own, an alias of the
//! shape
//! [`shared::containers`](crate::shared::containers) defines. What the
//! agent says is not here: it rides the begin's own main stream,
//! [`response`](super::response).

pub mod civilization;
pub mod enqueue;
pub mod postgres;
