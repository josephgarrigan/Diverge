//! The channels a provider opens on a caller during a run.
//!
//! Twelve: five the provider asks on its own account, seven it
//! relays from the container. The tools family has the same five of
//! its own, and two relayed. See [`Frame`].

mod frame;

pub use frame::*;
