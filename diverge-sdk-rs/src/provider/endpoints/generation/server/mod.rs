//! The server side of a generation request: what a provider sends.
//!
//! [`response`] is the whole of it. A provider answers whether the
//! generation stated is taken, and is done; it
//! opens no channel.
//!
//! # And a way to answer it
//!
//! The provider crate's `handle` performs the exchange rather than
//! describing it: hand it the
//! [`ScopeHandle`](crate::wire::server::scope_handle::ScopeHandle) a
//! [`Session`](crate::wire::server::session::Session) yielded, the
//! request, and the provider's record of which connection is in which
//! generation, and it answers — and ends what the rules of
//! [`generation`](super) say a statement ends.

pub mod response;
