//! Accounts: who a request is served for, and what they may do.
//!
//! An ACCOUNT is an identity — the `(issuer, subject)` a client's token
//! establishes in the mutual handshake — that this civilization admits, with
//! the [authorizer](crate::civilization::authorizer) its requests are put
//! to. Adding one is saying both: this identity may connect to this
//! civilization, and this decides what it may do. A connection
//! whose token names an identity that is no account's, and no
//! provider's this civilization accepts, is closed in the handshake, with no
//! frame; a civilization with no account admits no client at all.
//!
//! Every request a client sends is served for exactly one account —
//! the account the connection it arrived on is — once that account's
//! authorizer has authorized it. No container is served for an account: a
//! container's requests are put to its template's authorizer.
//!
//! An account is named by its identity, a [`Reference`]: one account
//! per identity. [`create`] makes one;
//! [`get`] answers one as a list would; [`list`] lists them, narrowed;
//! [`delete`] removes one; [`edit`] changes its description or its
//! authorizer;
//! [`disconnect`] closes every connection a client has as one — and a
//! delete and an edit close them too;
//! [`tag`] and [`untag`] change its tags. No account holds a key, and
//! no answer carries one: an identity's tokens are its issuer's.

mod reference;

pub use reference::*;

pub mod create;

pub mod delete;
pub mod disconnect;
pub mod edit;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;
