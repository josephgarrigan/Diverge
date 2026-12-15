//! Deleting a remote daemon's record. Refused while something names it
//! as the daemon it is on — a tool of that daemon's an agent lists, or
//! a FUSE mount of a volume there, an agent's or a template's: those
//! are taken first. A connection held to it is
//! dropped.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the daemon answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
