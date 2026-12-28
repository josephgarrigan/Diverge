//! The civilization a run puts its request to — reached only when a request
//! is put.

use std::future::Future;
use std::pin::Pin;

use diverge_sdk::wire::client::handle::Handle;

use super::Error;

/// How a handle to the civilization is had. The `diverge` binary dials a
/// civilization's address as an account — see [`Account`]; a program that
/// runs a request as a library has its own way, as a container has
/// the proxy beside it.
pub trait Dial: Send + Sync {
    /// A connection to the civilization, its handshake done and its router
    /// reading on a task of its own: the handle every request is put
    /// on. The connection ends when the handle is dropped.
    fn dial(&self) -> Pin<Box<dyn Future<Output = Result<Handle, Error>> + Send + '_>>;
}

/// The civilization a leaf dials, when its command line puts a request and
/// not something answered without one.
#[derive(Clone, Copy)]
pub struct Target<'a> {
    /// How it is reached.
    dial: &'a dyn Dial,
    /// The host's root, where the run is the `diverge` binary's.
    #[cfg(feature = "host")]
    root: Option<&'a std::path::Path>,
}

impl<'a> Target<'a> {
    /// The civilization `dial` reaches.
    pub fn new(dial: &'a dyn Dial) -> Target<'a> {
        Target {
            dial,
            #[cfg(feature = "host")]
            root: None,
        }
    }

    /// The civilization `account` reaches, for a run of the `diverge`
    /// binary's: one that has the host's root, which a request that
    /// is the host's own works on.
    #[cfg(feature = "host")]
    pub fn of(account: &'a Account<'a>) -> Target<'a> {
        Target { dial: account, root: Some(account.root) }
    }

    /// The host's root, where the run has one: a run put as a library
    /// has none.
    #[cfg(feature = "host")]
    pub fn root(&self) -> Option<&'a std::path::Path> {
        self.root
    }

    /// The civilization dialled: see [`Dial::dial`].
    pub async fn dial(&self) -> Result<Handle, Error> {
        self.dial.dial().await
    }
}

/// A civilization's address and an account of the root's: how the `diverge`
/// binary reaches a civilization.
#[cfg(feature = "host")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Account<'a> {
    /// The civilization's WebSocket address.
    pub address: &'a str,
    /// The root, whose identities hold the account's.
    pub root: &'a std::path::Path,
    /// The account: the identity the CLI presents.
    pub account: &'a crate::config::Account,
    /// The civilization's own identity, where the document states it: who
    /// must answer.
    pub expected: Option<&'a diverge_sdk::shared::Identity>,
}

#[cfg(feature = "host")]
impl Dial for Account<'_> {
    /// The civilization dialled as the account, with the SDK's
    /// [`dial`](diverge_sdk::wire::client::dial::dial): the
    /// handshake made as its connector by a
    /// [`Presenter`](diverge_sdk::identities::Presenter) — the
    /// account's access token presented, refreshed where it must be, with
    /// the account's key on this host; the civilization's token verified
    /// against its issuer's keys and the civilization held to the key it
    /// names; and, where the document states the civilization's identity,
    /// that identity and no other accepted — then the router reading on a
    /// task of its own, the handle every request is put on. Identities
    /// that could not be opened are [`Error::Identities`]; a socket
    /// that could not be made is [`Error::Dial`]; a handshake that did
    /// not complete — the account's token not to be had, or the civilization
    /// closing on it — [`Error::Handshake`].
    fn dial(&self) -> Pin<Box<dyn Future<Output = Result<Handle, Error>> + Send + '_>> {
        use diverge_sdk::identities::{Identities, Name, Presenter};
        use diverge_sdk::wire::client::dial::{DialError, dial};
        Box::pin(async move {
            let identities = Identities::open(self.root)
                .await
                .map_err(|error| Error::Identities(error.to_string()))?;
            let name = Name {
                issuer: self.account.issuer.clone(),
                subject: self.account.subject.clone(),
            };
            let presenter = Presenter::new(identities, name).expecting(self.expected.cloned());
            let (handle, run, _) = dial(self.address, &presenter, diverge_sdk::civilization::endpoints::cancels)
                .await
                .map_err(|error| match error {
                    DialError::Dial(why) => Error::Dial(why),
                    DialError::Handshake(why) => Error::Handshake(why),
                })?;
            tokio::spawn(run);
            Ok(handle)
        })
    }
}
