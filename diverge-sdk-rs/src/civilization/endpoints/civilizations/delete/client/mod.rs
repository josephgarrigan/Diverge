//! The client side of a civilizations delete: what a client sends.
//!
//! [`request`] is the whole of what goes on the wire; [`execute`]
//! performs the exchange and hands back the civilization's answer.

pub mod request;

pub mod execute;
