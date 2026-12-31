//! The postgres list response: the connections, one each, unauthorized, or a
//! failure. [`Frame`] is what a response frame holds — one
//! [`Connection`](crate::civilization::endpoints::postgres::Connection),
//! unauthorized, or a failure; the connection is defined beside the
//! family.

mod frame;

pub use frame::*;
