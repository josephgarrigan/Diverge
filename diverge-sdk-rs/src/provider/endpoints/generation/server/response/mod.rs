//! Generation response data.
//!
//! [`Frame`] is the answer: [`Current`](Frame::Current), or
//! [`Stale`](Frame::Stale) with the [`Stale`] it carries.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod frame;

pub use frame::*;
