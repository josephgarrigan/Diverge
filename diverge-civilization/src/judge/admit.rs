//! The handshake: a verified identity becomes an account, a provider,
//! a remote civilization, or nothing.

use std::net::IpAddr;
use std::sync::Arc;

use diverge_sdk::identities::{Identities, KeySets, Own};
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::handshake::{Authenticator, Judged, Peer, Presented};
use futures_util::future::BoxFuture;
use super::Who;
use crate::providers::ProviderBook;
use crate::store::identities::Kept;
use crate::store::{self, Store, accounts};

/// What a verified identity is to this civilization on a socket it accepted.
#[derive(Debug, Clone)]
pub enum Admitted {
    /// A client: the account the identity is.
    Client(Who),
    /// A provider the civilization works with.
    Provider(Identity),
}

/// Which connection a handshake is for: what decides the list the
/// other end must be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// A socket the civilization accepted: a provider with an enabled,
    /// incoming record admitting the source address, or an account — a
    /// client's, or the one another civilization dialled this one as.
    Admitted,
    /// A provider the civilization dialled: the one its enabled, outgoing
    /// record names.
    Provider,
}

/// The civilization's side of every handshake — with a client, a provider or
/// another civilization alike, accepted or dialled. The rules, the same for
/// every connection:
///
/// 1. **Presenting.** The civilization presents the token of its one
///    `identity` — see [`Own`] — on every socket it accepts, to every
///    civilization that reaches it, and to every provider it dials, whatever
///    issuer the other end's token is from. Only [`Toward`] presents
///    another: the account of ours a remote civilization's record names. The
///    token is all a handshake carries.
/// 2. **Verifying.** There is no list of issuers. The other end's
///    token is read for whom it claims to be, unsigned; that identity
///    is judged by rules 3 and 5; and only one that passes has its
///    token verified, against its own issuer's keys. A token claiming
///    anyone else is refused with nothing fetched.
/// 3. **The list.** The civilization has exactly one: its providers' records
///    — see [`ProviderBook`]. A provider that dials in must have an
///    enabled, incoming record whose ips contain the socket's
///    source; a provider that answers a dial must be exactly the one
///    the dial's enabled, outgoing record names — see
///    [`dialling`](Self::dialling). A civilization this civilization reaches is
///    judged by its record instead — see [`toward`](Self::toward) — and
///    one that reaches this civilization is on no list: it must be an account
///    of this civilization's. A socket the civilization accepted may also be an
///    account, a client, which is on no list.
/// 4. **Nothing is held.** A handshake takes nothing that another
///    connection has, a provider's or an account's. Any number of
///    connections are open under one identity at once: a provider's
///    are the provider's [pool](crate::pool), whichever end dialled
///    each; an account's are its clients, and the civilizations that
///    dialled this one as it. None is refused for another.
/// 5. **Accounts.** An identity that is an account's is admitted as a
///    client. An administrator is an account, one whose
///    every request is authorized: which are is settled at the start — see
///    [`sync_admins`](accounts::sync_admins) — and is what makes a fresh
///    civilization reachable, its administrators making the other accounts.
/// 6. **Refusing.** Anyone else is refused inside the handshake, which
///    closes the connection with no frame. A civilization with no account and
///    empty lists admits nothing at all.
///
/// [`expecting`](Self::expecting) is the authenticator one handshake
/// is made with; the civilization itself is none, so that no handshake is
/// made without saying which connection it is for.
#[derive(Debug)]
pub struct CivilizationAuthenticator {
    own: Own,
    /// The identities the civilization's database keeps.
    identities: Identities,
    /// The same, as the store keeps them.
    kept: Arc<Kept>,
    /// The root's identities, where the civilization uses them.
    files: Option<Identities>,
    providers: Arc<ProviderBook>,
    store: Store,
}

impl CivilizationAuthenticator {
    /// The civilization that is `own`, if its configuration names one,
    /// verifying by `key_sets`; its providers' records `providers`;
    /// admitting the accounts of `store`. It presents the identities that
    /// store keeps, and those of `files` it does not, where there are any.
    pub fn new(own: Option<Identity>, key_sets: KeySets, files: Option<Identities>, providers: Arc<ProviderBook>, store: Store) -> Result<CivilizationAuthenticator, diverge_sdk::identities::Error> {
        let kept = Arc::new(Kept::new(store.clone()));
        let identities = Identities::with(kept.clone())?;
        // The database's first: an identity in both is the database's.
        let presented = std::iter::once(identities.clone()).chain(files.clone()).collect();
        Ok(CivilizationAuthenticator {
            own: Own::of(presented, own, key_sets),
            identities,
            kept,
            files,
            providers,
            store,
        })
    }

    /// The authenticator for one handshake for `expected` — see rule
    /// 3.
    pub fn expecting(&self, expected: Expected) -> Judging<'_> {
        Judging { authenticator: self, expected, dialled: None }
    }

    /// The authenticator for one dial of the provider `identity`: the
    /// answer must be it, and its record enabled and outgoing — rule 3.
    pub fn dialling<'a>(&'a self, identity: &'a Identity) -> Judging<'a> {
        Judging { authenticator: self, expected: Expected::Provider, dialled: Some(identity) }
    }

    /// The authenticator for reaching the remote civilization `remote` as our
    /// account `ours` there, as a record of it names the two — see
    /// [`Toward`].
    pub fn toward(&self, ours: Identity, remote: Identity) -> Toward<'_> {
        Toward { authenticator: self, ours, remote }
    }

    /// What `identity` is to this civilization on an accepted socket, past
    /// its handshake: a provider on the list, else the account it is —
    /// see [`account`](Self::account) — else `None`.
    pub async fn admit(&self, identity: &Identity) -> Result<Option<Admitted>, store::Error> {
        if self.providers.accepts(identity) {
            return Ok(Some(Admitted::Provider(identity.clone())));
        }
        self.account(identity).await
    }

    /// The account `identity` is, as a client, or `None`: rule 5.
    pub async fn account(&self, identity: &Identity) -> Result<Option<Admitted>, store::Error> {
        let mut conn = self.store.acquire().await?;
        let account = accounts::by_identity(&mut conn, identity, false).await?;
        Ok(account.map(|account| Admitted::Client(Who::Account(account.id))))
    }

    /// The identity this civilization is, if its configuration names one:
    /// whom it answers every handshake as, and whom it dials every
    /// provider as.
    pub fn own(&self) -> Option<&Identity> {
        self.own.identity()
    }

    /// The identities the civilization's database keeps, as they are signed
    /// in by request.
    pub fn identities(&self) -> &Identities {
        &self.identities
    }

    /// The same identities, as the store keeps them: what a delete holds.
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// The root's identities, where the configuration's
    /// `filesystem_identities` has the civilization use them: only read,
    /// and only for an identity the database does not have.
    pub fn files(&self) -> Option<&Identities> {
        self.files.as_ref()
    }

    /// Rules 3 and 5 for `peer`, connected from `address`, nothing
    /// taken: `Ok` when it is a provider its record admits in this
    /// direction — the one `dialled` names, for a dial — or an account
    /// a civilization reaches this one as, or an account
    /// on an accepted socket; else why not. Asked of whom a token
    /// claims to be, before the token is verified — rule 2.
    async fn admissible(&self, expected: Expected, peer: &Peer, address: IpAddr, dialled: Option<&Identity>) -> Result<(), String> {
        match expected {
            Expected::Provider => {
                if dialled.is_some_and(|dialled| dialled != peer) {
                    return Err(format!("{peer} answered a dial of another provider"));
                }
                if self.providers.dials(peer).is_none() {
                    return Err(format!("{peer} is no enabled, outgoing provider"));
                }
                if !self.providers.accepts(peer) {
                    return Err(format!("{peer} is no provider of this civilization's"));
                }
                Ok(())
            }
            Expected::Admitted if self.providers.accepts(peer) => {
                if self.providers.admits(peer, address) { Ok(()) } else { Err(format!("{peer} may not dial in from {address}")) }
            }
            Expected::Admitted => match self.account(peer).await {
                Ok(Some(_)) => Ok(()),
                Ok(None) => Err(format!("{peer} is neither a provider nor an account")),
                Err(error) => Err(error.to_string()),
            },
        }
    }

}

/// The civilization's authenticator for one handshake: its own tokens, and
/// the list the other end must be on.
#[derive(Debug, Clone, Copy)]
pub struct Judging<'a> {
    authenticator: &'a CivilizationAuthenticator,
    expected: Expected,
    /// The provider a dial expects to answer, for a dial.
    dialled: Option<&'a Identity>,
}

impl Authenticator for Judging<'_> {
    fn present<'a>(&'a self) -> BoxFuture<'a, Result<Presented, String>> {
        Box::pin(self.authenticator.own.present())
    }

    fn verify<'a>(&'a self, token: &'a str, address: IpAddr) -> BoxFuture<'a, Result<Judged, String>> {
        Box::pin(async move {
            // Rule 2: whom it claims to be is judged first, and only
            // then is its issuer trusted and its keys fetched.
            let claimed = self.authenticator.own.claimed(token)?;
            self.authenticator.admissible(self.expected, &claimed, address, self.dialled).await?;
            // The identity, and the key its token names: the handshake
            // holds the other end to the key.
            let judged = self.authenticator.own.verify_from(token, &claimed.issuer).await?;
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

/// The civilization's authenticator for reaching one remote civilization as one
/// account of ours there, as a record of it names the two. The rules:
///
/// 1. **Presenting.** The access token of `ours`, one of the
///    civilization's identities, whatever its own `identity` is, and that
///    identity's key.
/// 2. **Verifying.** The answer's token is verified against the remote's
///    issuer's keys, that issuer trusted for this answer alone, and
///    must be bound to a key, which the handshake holds the remote to.
/// 3. **The one answer.** The answer must be `remote`, and nothing else:
///    a record names the civilization it reaches.
/// 4. **Nothing held.** Several records may reach the same remote, each
///    as another account of ours, at once: the record's one connection
///    is the civilization's live peer of that name, not a lock here.
#[derive(Debug, Clone)]
pub struct Toward<'a> {
    authenticator: &'a CivilizationAuthenticator,
    ours: Identity,
    remote: Identity,
}

impl Authenticator for Toward<'_> {
    fn present<'a>(&'a self) -> BoxFuture<'a, Result<Presented, String>> {
        Box::pin(async move {
            let name = diverge_sdk::identities::Name { issuer: self.ours.issuer.clone(), subject: self.ours.subject.clone() };
            self.authenticator.own.present_as(&name).await
        })
    }

    fn verify<'a>(&'a self, token: &'a str, _address: IpAddr) -> BoxFuture<'a, Result<Judged, String>> {
        Box::pin(async move {
            let judged = self.authenticator.own.verify_from(token, &self.remote.issuer).await?;
            if judged.peer != self.remote {
                return Err(format!("{} answered where {} was reached", judged.peer, self.remote));
            }
            Ok(judged)
        })
    }

    fn abandon<'a>(&'a self, _peer: &'a Peer) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}
