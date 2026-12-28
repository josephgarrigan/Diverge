//! The client side of a publish: what a client sends, and
//! [`execute`], which performs the exchange.

/// The one channel a client opens on the scope: its cancel.
pub mod channel_request;
pub mod request;

pub mod execute;
