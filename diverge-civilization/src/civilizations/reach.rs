//! One remote civilization the civilization keeps connections to.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Weak};

use arc_swap::ArcSwap;
use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::client::handle::Handle;
use diverge_sdk::wire::connection::Connection;
use diverge_sdk::wire::handshake::{self, Handshook};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::civilization::{Civilization, Kind};
use crate::pool::{Carries, Opened, Opener, Pool};
use crate::providers::{keepalive, peer_ip, url};
use crate::store::civilizations::Record;

/// What the civilization keeps of one connection to a remote civilization, beside
/// its handle: the address it was dialled at.
#[derive(Debug)]
pub struct Reach {
    /// The record's address as it was when the connection was dialled.
    pub address: String,
}

/// Nothing is asked of a remote civilization that its connections must
/// agree on: whoever answered is the civilization the record names, by its
/// handshake.
impl Carries for Reach {
    fn agrees(&self, _other: &Reach) -> Result<(), String> {
        Ok(())
    }
}

/// One remote civilization the civilization keeps connections to: what it has for
/// every record with an address, from the record's being added or
/// given one — or the civilization's start — to its being deleted or left
/// with none, or the civilization's stop. The rules:
///
/// 1. **Its connections are a pool**: see [`pool`](crate::pool). The
///    civilization dials every one of them, by [`Reaching`]; the other
///    direction — that civilization reaching this one — is a socket this
///    civilization accepts as any account's, and is none of these.
/// 2. **Each use is a scope on one of them.** A relayed request, an
///    image looked for:
///    each picks a connection — [`pick`](super::pick) — and opens its
///    scope there, beside whatever else the connection carries. A use
///    ends by ending its scope, and never by ending a connection.
/// 3. **The record's address is where connections are dialled.** An
///    edit of it is where the next is dialled, and the connections
///    dialled at the address before are retired: picked only where
///    there is no other, and closed once nothing is open on them —
///    or at once, where they leave no room under the most for the
///    fewest at the address the record has.
/// 4. **The lists are told** whenever how the pool stands changes:
///    the record's `connections` is the pool's count.
pub struct Remote {
    /// Its connections.
    pub pool: Arc<Pool<Reach>>,
    /// The record's address: rule 3.
    address: Arc<ArcSwap<String>>,
    /// The task of rule 4, until the remote is ended.
    telling: Mutex<Option<JoinHandle<()>>>,
}

impl Remote {
    /// The remote civilization of `record`, which has an address, begun with
    /// no connection: its pool made, dialling from now.
    pub fn start(civilization: &Arc<Civilization>, record: &Record) -> Arc<Remote> {
        let address = Arc::new(ArcSwap::from_pointee(record.address.clone()));
        let opener = Arc::new(Reaching {
            civilization: Arc::downgrade(civilization),
            id: record.id,
            ours: record.identity.clone(),
            remote: record.civilization.clone(),
            address: Arc::clone(&address),
        });
        let pool = Pool::new(civilization.connections, Some(opener as Arc<dyn Opener<Reach>>));
        // Rule 4.
        let telling = tokio::spawn({
            let (civilization, mut standing) = (Arc::clone(civilization), pool.standing());
            async move {
                while standing.changed().await.is_ok() {
                    civilization.live.changed(Kind::Civilizations);
                }
            }
        });
        Arc::new(Remote {
            pool,
            address,
            telling: Mutex::new(Some(telling)),
        })
    }

    /// The record's address is `address` from now: rule 3. Stored
    /// first and the connections dialled elsewhere retired after, so a
    /// connection being dialled at the old one either is found and
    /// retired or finds the new one as it enters — see
    /// [`current`](Opener::current).
    pub async fn readdress(&self, address: &str) {
        if self.address.load().as_str() == address {
            return;
        }
        self.address.store(Arc::new(address.to_string()));
        self.pool.retire_where(|reach| reach.address != address).await;
    }

    /// The remote is the civilization's no more: every connection to it
    /// closed, whatever is open on it, and nothing opened again.
    pub async fn end(&self, civilization: &Arc<Civilization>) {
        self.pool.close().await;
        if let Some(telling) = self.telling.lock().await.take() {
            telling.abort();
            let _ = telling.await;
        }
        civilization.live.changed(Kind::Civilizations);
    }
}

/// How the civilization opens a connection to a remote civilization: what the
/// remote's [`pool`](crate::pool) opens each of its connections by.
/// The rules:
///
/// 1. **At the record's address**, as it is when the open begins: a
///    `host:port`, or a URL with a scheme of its own, as a provider's
///    is — see [`url`] — dialled by the civilization itself. No provider is
///    asked, and none carries it.
/// 2. **As our account, to that civilization alone.** The handshake presents
///    the record's identity and admits only the record's remote — see
///    [`toward`](crate::judge::CivilizationAuthenticator::toward). Whatever
///    else answers at the address, the address being wrong or
///    another's, is an open that fails: an address says where to dial,
///    and never who is there.
/// 3. **Nothing is timed.** The dial and the handshake each wait for
///    as long as they take. A remote that vanishes without closing is
///    told by the transport's own [`keepalive`], which ends the socket.
/// 4. **Why is said.** An open that fails says why, in the civilization's
///    words, which is what a use that finds no connection is told, and
///    what begins the pool's pause, in which nothing is dialled.
/// 5. **Nothing is stated.** A connection to a civilization is its account's
///    like any client's, and is in no generation.
pub struct Reaching {
    /// The civilization, for as long as it runs.
    civilization: Weak<Civilization>,
    /// The record, by its ID.
    id: CivilizationId,
    /// Our account there: the identity presented.
    ours: Identity,
    /// The remote: the one identity that may answer.
    remote: Identity,
    /// The record's address, as it stands.
    address: Arc<ArcSwap<String>>,
}

impl Opener<Reach> for Reaching {
    fn open<'a>(&'a self, pool: &'a Arc<Pool<Reach>>) -> Pin<Box<dyn Future<Output = Result<Opened<Reach>, String>> + Send + 'a>> {
        Box::pin(async move {
            let Some(civilization) = self.civilization.upgrade() else {
                return Err("the civilization is stopping".to_string());
            };
            // Rule 1.
            let address = self.address.load_full();
            let socket = keepalive::connect(&url(&address))
                .await
                .map_err(|error| format!("the civilization `{}` could not be dialled at {address}: {error}", self.id))?;
            let ip = peer_ip(&socket);
            // Rule 2.
            let authenticator = civilization.authenticator.toward(self.ours.clone(), self.remote.clone());
            let Handshook { connection, .. } = handshake::connect(Connection::Outgoing(socket), &authenticator, ip)
                .await
                .map_err(|error| format!("the handshake with the civilization `{}` at {address} did not complete: {error}", self.id))?;
            let era = pool.era();
            let (handle, router) = Handle::open(connection, diverge_sdk::civilization::endpoints::cancels);
            Ok(Opened {
                handle,
                reading: Box::pin(async move {
                    let _ = router.run().await;
                }),
                carries: Reach { address: (*address).clone() },
                era,
            })
        })
    }

    /// A connection dialled at an address the record has no more is
    /// not one this opens now.
    fn current(&self, carries: &Reach) -> bool {
        carries.address == *self.address.load().as_str()
    }
}
