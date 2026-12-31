//! The get response: the mode, unauthorized, or a failure. The mode comes
//! back as [`Mode`](crate::civilization::endpoints::postgres::Mode), the very
//! shape the civilization's configuration gives it in, defined beside the
//! family and not repeated here — but for a remote mode's password,
//! which is never answered.

mod frame;

pub use frame::*;
