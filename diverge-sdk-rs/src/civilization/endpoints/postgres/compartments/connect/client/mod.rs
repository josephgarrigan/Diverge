//! The client side of a connect: what a client sends.
//!
//! [`request`] opens the scope, and [`channel_request`] is every
//! channel a client may open on it: the close, and bytes for the
//! database. [`execute`] performs the exchange: what the database
//! says, and the handle that writes.

pub mod channel_request;
pub mod execute;
pub mod request;
