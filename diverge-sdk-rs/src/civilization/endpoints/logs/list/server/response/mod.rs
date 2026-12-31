//! The logs response: the entries, one each, unauthorized, or a failure.
//!
//! [`Frame`] is what a response frame holds — one [`Entry`], unauthorized,
//! or a failure. An [`Entry`] is one item of the log, wrapped in its
//! subject's kind.

mod frame;

pub use frame::*;
