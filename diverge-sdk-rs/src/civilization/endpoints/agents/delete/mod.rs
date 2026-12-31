//! Deleting an agent by name.
//!
//! One request, one answer. A client names an agent of its own; the
//! civilization answers that the agent is deleted, that no agent has that
//! name, that the agent is active and was left as it is, that a tool it
//! owns is an [authorizer](crate::civilization::authorizer) something
//! names and the agent was left as it is, or that it failed, and the scope finishes. A deleted agent's container is
//! stopped and its name is free for a [`create`](super::create). The
//! tools it owns are deleted with it, and every other tool it had is
//! left: see [`tools`](crate::civilization::endpoints::tools).
//! A tool template that names one of those its authorizer goes with them
//! where it is the agent's alone, and is why the delete is refused where it
//! is not: see [`authorizer`](crate::civilization::authorizer).
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer
//! is in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
