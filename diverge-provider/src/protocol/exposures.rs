//! What is exposed through this provider, by base URL and path.

use diverge_sdk::shared::Identity;
use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{Mutex, oneshot, watch};

use diverge_sdk::wire::server::scope_handle::ScopeHandle;

/// Every exposure open on this provider — every `expose::run` scope
/// past its `Exposed` — by the base URL of the identity that opened
/// it and by its path: what a request arriving at the provider's
/// exposing listener has to find, whatever connection the scope is
/// on.
///
/// One per provider that exposes, shared across every connection's
/// [`handle`](super::handle::handle), as the
/// [`Directory`](super::directory::Directory) is. A provider that
/// does not expose has none, which is how the two handlers know to
/// answer `Unsupported`.
///
/// # The base URL is the provider's
///
/// How base URLs differ between identities is not the protocol's to
/// say, so it is handed in: `base`, the provider's own function from
/// an identity to its base URL, with no trailing `/`. The rules it is
/// held to are the protocol's — the same URL for the same identity,
/// always, and a different one for every other — and this type relies
/// on them: an exposure is kept under its identity's base URL, so two
/// identities that were given one URL would share their paths.
pub struct Exposures {
    base: Box<dyn Fn(&Identity) -> String + Send + Sync>,
    exposed: Mutex<HashMap<String, HashMap<String, Arc<Exposure>>>>,
}

/// One exposure: where its requests go, and the word that it is over.
pub struct Exposure {
    /// Where every request to the exposure is forwarded: the
    /// connector, on its `expose::run` scope.
    pub connector: Connector,
    /// `true` once the exposure has ended: every request in flight on
    /// it is dropped.
    ended: watch::Sender<bool>,
}

/// The connector an exposure's requests go to: the scope, and the
/// requests being paired on it.
pub struct Connector {
    /// The `expose::run` scope: where the provider's half of every
    /// request is opened, and where the connector opens its own.
    pub scope: Arc<ScopeHandle>,
    /// The next request id.
    next: Mutex<u32>,
    /// Every request whose connector's half has not opened yet, by
    /// id: what hands the half's channel number to the forward
    /// waiting for it.
    waiting: Mutex<HashMap<u32, oneshot::Sender<u32>>>,
}

impl Exposures {
    /// The exposures of a provider whose base URLs are `base`'s.
    pub fn new(base: impl Fn(&Identity) -> String + Send + Sync + 'static) -> Self {
        Exposures {
            base: Box::new(base),
            exposed: Mutex::new(HashMap::new()),
        }
    }

    /// The base URL of `identity`: what `expose::url` answers.
    pub fn base(&self, identity: &Identity) -> String {
        (self.base)(identity)
    }

    /// `identity` exposes `path`, served by `connector`, from now until
    /// [`release`](Self::release): `None` when it exposes that path
    /// already, and nothing changed.
    pub(crate) async fn take(&self, identity: &Identity, path: &str, connector: Connector) -> Option<Arc<Exposure>> {
        let mut exposed = self.exposed.lock().await;
        let paths = exposed.entry(self.base(identity)).or_default();
        if paths.contains_key(path) {
            return None;
        }
        let exposure = Arc::new(Exposure {
            connector,
            ended: watch::channel(false).0,
        });
        paths.insert(path.to_string(), Arc::clone(&exposure));
        Some(exposure)
    }

    /// The exposure of `path` by `identity` is over: nothing finds it
    /// any more, and every request in flight on it hears so.
    pub(crate) async fn release(&self, identity: &Identity, path: &str) {
        let mut exposed = self.exposed.lock().await;
        let base = self.base(identity);
        let Some(paths) = exposed.get_mut(&base) else {
            return;
        };
        if let Some(exposure) = paths.remove(path) {
            // `send_replace`, not `send`: a value sent with no receiver
            // is discarded, and a forward that looks later must still
            // read the end.
            exposure.ended.send_replace(true);
        }
        if paths.is_empty() {
            exposed.remove(&base);
        }
    }

    /// The exposure at `path` beneath the base URL `base`, if there is
    /// one.
    pub async fn find(&self, base: &str, path: &str) -> Option<Arc<Exposure>> {
        self.exposed.lock().await.get(base)?.get(path).cloned()
    }
}

impl Exposure {
    /// `true` once the exposure has ended. A receiver whose sender is
    /// gone reads the same.
    pub fn ended(&self) -> watch::Receiver<bool> {
        self.ended.subscribe()
    }
}

impl Connector {
    /// The pairing of an exposure served on `scope`.
    pub(crate) fn new(scope: Arc<ScopeHandle>) -> Self {
        Connector {
            scope,
            next: Mutex::new(1),
            waiting: Mutex::new(HashMap::new()),
        }
    }

    /// Mint an id for a request, and the receiver that is handed the
    /// connector's half when it opens.
    pub async fn open(&self) -> (u32, oneshot::Receiver<u32>) {
        let id = {
            let mut next = self.next.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };
        let (sender, receiver) = oneshot::channel();
        self.waiting.lock().await.insert(id, sender);
        (id, receiver)
    }

    /// The connector opened its half of the request under `id`, on
    /// `channel` of the scope: handed to whoever waits for it. An id
    /// nobody waits for — never minted, its request over, or its half
    /// open already — is `false`, and the half is answered with
    /// nothing.
    pub(crate) async fn deliver(&self, id: u32, channel: u32) -> bool {
        match self.waiting.lock().await.remove(&id) {
            Some(sender) => sender.send(channel).is_ok(),
            None => false,
        }
    }

    /// The request under `id` is over before its half opened: a half
    /// opened later finds nothing.
    pub async fn forget(&self, id: u32) {
        self.waiting.lock().await.remove(&id);
    }
}

impl std::fmt::Debug for Exposures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("Exposures");
        match self.exposed.try_lock() {
            Ok(exposed) => debug.field("exposed", &exposed.values().map(HashMap::len).sum::<usize>()),
            Err(_) => debug.field("exposed", &"locked"),
        };
        debug.finish()
    }
}
