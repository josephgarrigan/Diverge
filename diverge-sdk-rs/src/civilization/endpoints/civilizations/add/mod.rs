//! Adding a remote civilization: one account of ours on it. One request, one
//! answer: added, with the record's ID; a record of that ID already,
//! with it; unauthorized; or a failure — and the scope finishes.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
