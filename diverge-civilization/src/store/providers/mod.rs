//! The providers the civilization works with: one record per provider
//! identity.
//!
//! A record names the provider by the identity its token establishes,
//! and carries the [`Direction`](diverge_sdk::civilization::endpoints::providers::Direction)
//! its connection is made in, whether it is enabled, a description, tags, when it was added and by
//! whom. A record a tool template names in what it exposes
//! is not deleted — see [`in_use`].
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod providers;

pub use providers::*;
