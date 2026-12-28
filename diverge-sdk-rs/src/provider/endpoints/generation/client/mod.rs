//! The client side of a generation request: what a client sends.
//!
//! [`request`] is the whole of what goes on the wire: the
//! [`Generation`](super::Generation) the connection is in from now
//! on.
//!
//! # And a way to use it
//!
//! [`execute`] performs the exchange rather than describing it: hand
//! it a [`Handle`](crate::wire::client::handle::Handle) and the
//! request, and it says whether the generation was taken.

pub mod request;

pub mod execute;
