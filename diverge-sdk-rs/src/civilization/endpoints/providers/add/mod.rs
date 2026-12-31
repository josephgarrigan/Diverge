//! Adding a provider: its record, by its identity — the direction it is
//! reached in, whether it is
//! enabled — kept, and an outgoing one dialled at once when enabled.
//! One request, one answer: added, a record of that identity already,
//! unauthorized, or a failure — and the scope finishes.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
