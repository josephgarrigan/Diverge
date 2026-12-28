//! Deleting an agent by name.
//!
//! One request, one answer. A client names an agent of its own; the
//! civilization answers that the agent is deleted, that no agent has that
//! name, that the agent is active and was left as it is, or that it
//! failed, and the scope finishes. A deleted agent's container is
//! stopped and its name is free for a [`create`](super::create). The
//! tools it owns are deleted with it, and so is each tool it had that
//! nothing else has: see [`tools`](crate::civilization::endpoints::tools).
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer
//! is in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
