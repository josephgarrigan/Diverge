//! The provider's side of every handshake.
//!
//! [`ProviderAuthenticator`] holds the provider's side, and a
//! [`Judging`] of it is what one handshake asks: the provider's own
//! token, and whether a peer's token is one the provider serves on
//! that connection. The rules:
//!
//! 1. **Presenting.** The provider presents the token of its one
//!    `identity`, whatever issuer the peer's is from — see
//!    [`Own`](diverge_sdk::identities::Own).
//! 2. **Verifying.** There is no list of issuers. A peer's token is
//!    read for whom it claims to be, unsigned; one claiming an identity
//!    rule 3 does not admit is refused with nothing fetched; and only
//!    then is the token verified, against its own issuer's keys.
//! 3. **Admitting.** A peer that dialled the provider is admitted
//!    exactly when its `(issuer, subject)` is in `incoming`, or its
//!    issuer is one the provider admits every subject of — none, for
//!    a provider run from its configuration, which names identities
//!    and no issuer; see
//!    [`admitting_issuers`](ProviderAuthenticator::admitting_issuers).
//!    A peer
//!    the provider dialled, exactly when it is the identity that
//!    `outgoing` entry names. Neither list has a say over the other's
//!    connections.
//! 4. **Holding nothing.** A handshake takes nothing that another
//!    connection has: an identity is served over as many connections
//!    as it makes, each by itself, and a connection's end is that
//!    connection's alone. Which of an identity's connections are its
//!    own now is the identity's to say, after the handshake, by its
//!    [generation](crate::protocol::generations::Generations).
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod authenticator;

pub use authenticator::*;
