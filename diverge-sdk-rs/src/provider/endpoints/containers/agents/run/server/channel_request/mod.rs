//! The channels a provider opens on a caller during a run.
//!
//! Thirteen: six the provider asks on its own account, seven it
//! relays from the container. The tools family has the same six of
//! its own — its registration carries no dependencies, which a tool
//! container is never asked about — and two relayed. See
//! [`Frame`].

mod frame;

pub use frame::*;
