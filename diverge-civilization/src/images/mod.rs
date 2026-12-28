//! The civilization's Stores: the images it owns on each provider, as the
//! providers list them.
//!
//! An image is no record of the civilization's. What the civilization holds is the
//! `images::list` stream of each connected provider that keeps a Store,
//! while it is connected — one listing to a provider, whatever the
//! number of its connections — kept as a [`Mirror`], which [`keep`] fills and the
//! civilization's own `images list` reads, instead of asking the provider.
//! [`handle`] is a connection to ask one on, and [`Error`] why a
//! provider could not be asked.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod error;
mod mirror;
mod provider;
mod watch;
mod whole;

pub use error::*;
pub use mirror::*;
pub use provider::*;
pub use watch::*;
pub use whole::*;
