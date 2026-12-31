//! The channels a provider opens on a caller during a run.
//!
//! Seven: five the provider asks on its own account, two it relays
//! from the container. See [`Frame`].

mod frame;

pub use frame::*;
