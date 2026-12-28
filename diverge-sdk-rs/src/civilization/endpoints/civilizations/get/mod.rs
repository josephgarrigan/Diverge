//! Getting one civilization. One request, one answer. A client names a civilization's
//! record by its ID; the civilization answers with the civilization as a list would
//! report it, that no record has that ID, or that it failed, and the
//! scope finishes.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
