//! Creating an agent under a name.
//!
//! One request, one answer. A client names the
//! [`template`](super::templates) an agent is made from, and the name it wants the agent held
//! under; the civilization answers that the agent is created, with its
//! template, its index and its name, that the name is already in use,
//! or that it failed, and the scope finishes. An
//! agent holds no account: what it may ask of the civilization is what its
//! program declares at its registration, and no create says. The agent's
//! life is not this
//! scope's: it goes on after the finish, reached by its name or by its
//! template and the index answered, until a
//! [`delete`](super::delete).
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer
//! is in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
