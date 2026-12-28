//! Where a transfer lands.
//!
//! A transfer — an
//! [agent's](crate::civilization::endpoints::agents::transfer) or a
//! [tool's](crate::civilization::endpoints::tools::transfer) — copies a
//! file or a directory out of its source into a [`Destination`]: a
//! path in an agent's container, or a path in a tool's, and the bytes never reach the client. The destination is
//! one shape for the two, defined here.

mod destination;

pub use destination::*;
