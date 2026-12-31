//! Who a connection is, and what a list's filter lets through.
//!
//! One judgment is made here, at the handshake: the
//! [`CivilizationAuthenticator`] verifies the token the other end
//! presents and [`admit`](CivilizationAuthenticator::admit)s the
//! `(issuer, subject)` it establishes as [`Admitted`] — a provider the
//! civilization's records accept, or the account that identity is, a
//! [`Who`] — or as nothing, which is the socket closed. With no account
//! and no accepted provider, nothing is admitted. A container's
//! `/civilization` connection — an agent's or a tool's — is admitted by
//! no token: its [`Who`] is the container itself, [`Running`].
//!
//! What whoever was admitted may do is not decided here: every request
//! is put to its caller's authorizer, by
//! [`authorizers`](crate::authorizers).
//!
//! [`filter`] is every list's filter, read as a test of one record.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod admit;
mod agent_state;
mod running;
mod who;

pub use admit::*;
pub use agent_state::*;
pub use running::*;
pub use who::*;

pub mod filter;
