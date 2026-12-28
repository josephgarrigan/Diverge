//! The client side of an image push: what a client sends.
//!
//! [`request`] opens the scope; [`channel_response`] is what the client
//! answers on the channels the civilization opens — a manifest, a blob, a
//! proof. The one channel a client opens of its own on a push is its
//! cancel, in [`channel_request`].
//!
//! # And a way to use it
//!
//! [`execute`] performs the exchange rather than describing it: hand
//! it a [`Handle`](crate::wire::client::handle::Handle), a
//! [`request::Frame`] and the caller's
//! [`OciStore`](crate::provider::client::OciStore), and read the
//! push's progress and its result off the stream it hands back, while
//! the civilization's asks are answered from the store.

pub mod channel_response;
/// The one channel a client opens on the scope: its cancel.
pub mod channel_request;
pub mod request;

pub mod execute;
