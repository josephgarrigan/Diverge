//! The channels a provider opens on a caller during a run.
//!
//! Eight: six the provider asks on its own account — the
//! registration among them, carrying no dependencies, which only an
//! agent container declares — two it relays from the container.
//! See [`Frame`].

mod frame;

pub use frame::*;
