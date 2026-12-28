//! Who the provider is, and whom it serves.

use std::collections::HashSet;
use std::net::IpAddr;

use diverge_sdk::identities::Own;
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::handshake::{Authenticator, Judged, Peer, Presented};
use futures_util::future::BoxFuture;

/// The provider's own identity, and the identities that may dial it —
/// see the [rules](super).
#[derive(Debug)]
pub struct ProviderAuthenticator {
    own: Own,
    incoming: HashSet<Identity>,
    /// The issuers every subject of which may dial the provider.
    issuers: HashSet<String>,
}

impl ProviderAuthenticator {
    /// The provider as `own` presents it, dialled by `incoming`.
    pub fn new(own: Own, incoming: impl IntoIterator<Item = Identity>) -> ProviderAuthenticator {
        ProviderAuthenticator { own, incoming: incoming.into_iter().collect(), issuers: HashSet::new() }
    }

    /// This, admitting besides every subject of each of `issuers`: a
    /// peer that dialled is admitted where its issuer is one of them,
    /// whatever its subject, its token verified against that issuer's
    /// keys as any is. For a provider that serves whoever an issuer
    /// vouches for, which no configuration of the provider's asks:
    /// it is whoever builds on this crate that does.
    pub fn admitting_issuers(mut self, issuers: impl IntoIterator<Item = String>) -> ProviderAuthenticator {
        self.issuers.extend(issuers);
        self
    }

    /// The authenticator for one handshake on a connection a peer
    /// dialled: the peer must be in `incoming` — rule 3.
    pub fn admitting(&self) -> Judging<'_> {
        Judging { authenticator: self, dialled: None }
    }

    /// The authenticator for one dial of the peer `identity`: the
    /// answer must be it — rule 3.
    pub fn dialling<'a>(&'a self, identity: &'a Identity) -> Judging<'a> {
        Judging { authenticator: self, dialled: Some(identity) }
    }
}

/// The provider's authenticator for one handshake: its own token, and
/// whom the other end must be.
#[derive(Debug, Clone, Copy)]
pub struct Judging<'a> {
    authenticator: &'a ProviderAuthenticator,
    /// The peer a dial expects to answer, for a dial; `None` on a
    /// connection a peer dialled.
    dialled: Option<&'a Identity>,
}

impl Authenticator for Judging<'_> {
    fn present<'a>(&'a self) -> BoxFuture<'a, Result<Presented, String>> {
        Box::pin(self.authenticator.own.present())
    }

    fn verify<'a>(&'a self, token: &'a str, _address: IpAddr) -> BoxFuture<'a, Result<Judged, String>> {
        Box::pin(async move {
            // Rule 2: whom it claims to be is judged first, and only
            // then is its issuer trusted and its keys fetched.
            let this = self.authenticator;
            let claimed = this.own.claimed(token)?;
            match self.dialled {
                Some(dialled) if dialled != &claimed => return Err(format!("{claimed} answered a dial of {dialled}")),
                None if !this.incoming.contains(&claimed) && !this.issuers.contains(&claimed.issuer) => return Err(format!("{claimed} is not an identity that may dial this provider")),
                _ => {}
            }
            // The identity, and the key its token names: the handshake
            // holds the other end to the key.
            let judged = this.own.verify_from(token, &claimed.issuer).await?;
            let peer = &judged.peer;
            if *peer != claimed {
                return Err(format!("{peer} is not {claimed}, whom the token claimed"));
            }
            Ok(judged)
        })
    }

    /// Nothing to give back: a handshake holds nothing — rule 4.
    fn abandon<'a>(&'a self, _peer: &'a Peer) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}
