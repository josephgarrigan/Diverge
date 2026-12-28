//! The connections to providers, in both directions, with the civilization
//! as the caller on each.
//!
//! A provider is a record: its identity, the direction its connections
//! are made in, and whether it is enabled — read by every connection
//! from the [`ProviderBook`]. For every enabled record the civilization has a
//! [`Provider`]: a [pool](crate::pool) of connections to it, any
//! number at once, each used for whatever is asked next by the pool's
//! own rules. An outgoing one's pool opens its connections itself, by
//! [`Dial`]: the record's address connected to, the
//! [`handshake`](diverge_sdk::wire::handshake) made as the connector
//! from the provider's own issuer, and an open that fails tried again
//! after the pool's pause. An incoming one's pool is given what the
//! provider dials in on — admitted at the handshake by its identity
//! and its source address, in
//! [`serve::connection`](crate::serve::connection), and handed to
//! [`accepted`] — and opens none. [`start_all`] begins every
//! provider at the civilization's start, [`stop_all`] ends them at its
//! stop, and [`reconcile`] is how a change to a record takes effect on
//! its provider and its connections.
//!
//! Whichever end dialled, [`prepare`] is the one way a socket becomes
//! a connection the civilization uses: the socket split into the SDK's
//! client router and handle; the civilization's generation stated — see
//! [`Stating`] — so that the provider ends the connections the civilization
//! lost without the provider hearing of it; the provider asked its
//! info — so that a socket that is not a provider never counts as one
//! connected — and the answer judged. A provider that answers the
//! civilization's own version is one whose connection joins the pool, with
//! the answer kept beside it as its [`Link`]: the provider is
//! CONNECTED while its pool has a connection, the one standing in
//! which it is used, and never for anything the capabilities it
//! answered exclude. A provider that answers another version is a
//! DIFFERENT VERSION: one connection to it is held open and used for
//! nothing, and no other is opened while it is — [`hold_different`].
//!
//! What is a provider's and no one connection's — its capacity, asked
//! again and again by [`poll_capacity`], and the listing of
//! the civilization's Store on it — is kept by one task to a
//! provider while it is connected: [`serve`]. A connection is closed
//! for its record only when the record is disabled, or edited so that
//! its `ips` no longer admit the connection's [`Source`]. [`url`] is
//! the one rule for a dialled address as a URL. [`Error`] is why a
//! socket did not become a connection.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod book;
mod capacity;
mod dial;
mod error;
mod generation;
mod join;
pub mod keepalive;
mod link;
mod provider;
mod services;
mod source;
mod url;

pub use book::*;
pub use capacity::*;
pub use dial::*;
pub use error::*;
pub use generation::*;
pub use join::*;
pub use link::*;
pub use provider::*;
pub use services::*;
pub use source::*;
pub use url::*;
