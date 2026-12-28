//! One provider the civilization works with now.

use std::sync::Arc;

use diverge_sdk::provider::endpoints::info::server::response::Frame as Info;
use diverge_sdk::shared::Identity;
use diverge_sdk::wire::client::handle::Handle;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use super::{Dial, Link, Source, Stating};
use crate::civilization::Civilization;
use crate::pool::{Opener, Pool};

/// One provider the civilization works with now: what it has for every
/// enabled record, from the record's being enabled — or the civilization's
/// start — to its being disabled, or the civilization's stop. The rules:
///
/// 1. **Its connections are a pool**: see [`pool`](crate::pool). One
///    the civilization dials opens its own, by [`Dial`]; one that dials the
///    civilization is given what the listener accepts —
///    [`accepted`](super::accepted) — and opens none.
/// 2. **Connected is a connection in the pool.** Only a connection of
///    the civilization's own version joins it, so a provider with one is one
///    the civilization uses, and what it answered its info is read off any
///    of them.
/// 3. **What is the provider's and no connection's is kept beside**:
///    the generation the civilization states to it, and the one connection
///    of another version it may be holding — [`Shared`] — and the task
///    that keeps its capacity and its listings while it is connected —
///    [`serve`](super::serve).
pub struct Provider {
    /// Its connections.
    pub pool: Arc<Pool<Link>>,
    /// What is the provider's and no one connection's.
    pub shared: Arc<Shared>,
    /// The task of [`serve`](super::serve), until the provider is
    /// ended.
    services: Mutex<Option<JoinHandle<()>>>,
}

/// What every connection to one provider is made with, and what is
/// kept of the provider when none of them is used.
#[derive(Debug, Default)]
pub struct Shared {
    /// The generation the civilization states to the provider.
    pub stating: Stating,
    /// The connection of another version held open, if one is: see
    /// [`hold_different`](super::hold_different).
    pub(super) different: Mutex<Option<Different>>,
}

/// A connection to a provider that answered a version that is not the
/// civilization's, held open and used for nothing.
#[derive(Debug)]
pub(super) struct Different {
    /// What the provider answered.
    pub info: Arc<Info>,
    /// How the connection was made.
    pub source: Source,
    /// Its handle, by which it is closed.
    pub handle: Handle,
}

impl Shared {
    /// What the provider answered on the connection of another version
    /// held now, if one is.
    pub async fn different(&self) -> Option<Arc<Info>> {
        self.different.lock().await.as_ref().map(|different| Arc::clone(&different.info))
    }

    /// The connection of another version held, closed, where `gone`
    /// says so of how it was made: it ends as its socket ending does.
    pub async fn close_different(&self, gone: impl Fn(Source) -> bool) {
        if let Some(different) = self.different.lock().await.as_ref()
            && gone(different.source)
        {
            different.handle.close();
        }
    }
}

impl Provider {
    /// The provider `identity`, begun with no connection: its pool
    /// made — opening its own where the civilization is the one that dials,
    /// `dialled` — and its services started.
    pub fn start(civilization: &Arc<Civilization>, identity: Identity, dialled: bool) -> Arc<Provider> {
        let shared = Arc::new(Shared::default());
        let opener = dialled.then(|| {
            Arc::new(Dial {
                civilization: Arc::downgrade(civilization),
                identity: identity.clone(),
                shared: Arc::clone(&shared),
            }) as Arc<dyn Opener<Link>>
        });
        let pool = Pool::new(civilization.connections, opener);
        let services = tokio::spawn(super::serve(Arc::clone(civilization), identity, Arc::clone(&pool)));
        Arc::new(Provider {
            pool,
            shared,
            services: Mutex::new(Some(services)),
        })
    }

    /// The provider `identity` is the civilization's no more: every
    /// connection to it closed, whatever is open on it, nothing opened
    /// again, its services ended — waited for, so nothing of them
    /// writes after — and what the civilization kept of it let go.
    pub async fn end(&self, civilization: &Arc<Civilization>, identity: &Identity) {
        self.pool.close().await;
        self.shared.close_different(|_| true).await;
        if let Some(services) = self.services.lock().await.take() {
            services.abort();
            let _ = services.await;
        }
        civilization.live.provider_down(identity).await;
        crate::exposures::sync_soon(civilization);
    }
}
