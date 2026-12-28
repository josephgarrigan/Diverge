//! The server side of a logs read: what the civilization sends.
//!
//! [`response`] is the whole of it. The civilization answers with what
//! matches, and watching goes on answering; it opens no channels of
//! its own, so there is no `request` here.

pub mod response;
