//! The server side of a disconnect: what the civilization sends.
//!
//! [`response`] is the whole of it. The civilization answers and is done; it
//! opens no channels of its own for this, so there is no `request`
//! here.

pub mod response;
