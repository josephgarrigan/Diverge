//! The server side of a postgres list: what the civilization sends.
//!
//! [`response`] is the whole of it: a connection added, changed or removed,
//! the word that the list is whole, unauthorized, or the error. The
//! civilization opens no channel of its own on a list; the one channel on
//! it is the client's cancel.

pub mod response;
