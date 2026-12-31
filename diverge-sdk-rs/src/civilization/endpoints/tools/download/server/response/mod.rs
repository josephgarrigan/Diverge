//! The download response: one chunk each, no such tool
//! or no such path,
//! unauthorized, or a failure.
//!
//! [`Frame`] is what a response frame holds. A chunk is the civilization's
//! one [`Chunk`](crate::civilization::download::Chunk), defined beside the
//! other families' downloads and not repeated here.

mod frame;

pub use frame::*;
