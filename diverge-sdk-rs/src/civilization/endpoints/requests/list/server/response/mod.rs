//! The list response: a request added, changed or removed, the word
//! that the list is whole, unauthorized, or a failure.
//!
//! [`Frame`] is what a response frame holds — one [`Request`] as it
//! comes to be listed, changes, or goes, the word, unauthorized, or a
//! failure. [`Request`] is what one request is.

mod frame;
mod request;

pub use frame::*;
pub use request::*;
