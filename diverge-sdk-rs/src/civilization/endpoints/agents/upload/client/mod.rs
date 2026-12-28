//! The client side of an upload: what a client sends.
//!
//! [`request`] opens the scope: the agent, the destination, and a
//! directory's files. [`channel_response`] is what the client answers
//! each content channel the civilization opens with: the file's bytes in
//! pieces, then the finish. [`channel_request`] is the one channel a
//! client opens of its own: the upload's cancel.
//!
//! # And a way to use it
//!
//! [`execute`] performs the exchange rather than describing it: hand it
//! a [`Handle`](crate::wire::client::handle::Handle) and the request,
//! and get the civilization's answer.

pub mod channel_response;
/// The one channel a client opens on the scope: its cancel.
pub mod channel_request;
pub mod request;

pub mod execute;
