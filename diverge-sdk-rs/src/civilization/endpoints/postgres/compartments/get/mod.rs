//! Getting one compartment. One request, one answer. A client names
//! a compartment; the civilization answers with it as a list would report
//! it, that there is none, unauthorized, or that it failed, and the scope
//! finishes.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
