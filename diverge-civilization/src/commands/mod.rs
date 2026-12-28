//! Every request a requester puts to the civilization, kept in its own book.
//!
//! [`record`] is called once per scope request, at the one place every
//! request passes, and keeps the request as
//! [`command_log`](diverge_sdk::civilization::command_log) states: its path,
//! its body with what may be a secret replaced ([`body`]), and whether the civilization
//! let it through — told by the scope's
//! [`Verdict`](diverge_sdk::wire::server::verdict::Verdict), the first
//! answer compared with the request's own `Forbidden`, or the handler's
//! word that it let the request through before a slow answer. The book
//! is the requester's ([`Commander`]): an account's, or the
//! container's own log for a tool's container
//! and for an agent's.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod commander;
mod record;
mod redact;

pub use commander::*;
pub use record::*;
pub use redact::*;
