//! The containers a provider is running, by id.

use diverge_sdk::shared::Identity;
use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::Mutex;

use diverge_sdk::wire::client::handle::Handle;

/// Every container running under this provider, by the
/// [`Id`](diverge_sdk::shared::containers::response::Id) its run was
/// given — what a transfer has to find, on whatever connection it
/// arrives.
///
/// One per provider, shared across every connection's
/// [`handle`](super::handle::handle): a transfer names a container its
/// runner may have started from another socket entirely, so the map
/// cannot live in a connection. A run handler inserts its container
/// once the id is minted and removes it when the run ends; a
/// transfer looks an id up, getting the connection to
/// the container's proxy, which its write rides.
///
/// # The id is a capability
///
/// Minted here, by [`mint`](Self::mint), as a v4 UUID: holding one is
/// what lets its runner name the container elsewhere, so it is
/// unguessable and never derived from anything a caller chose. The
/// map is never enumerated and never watched: a container is found by
/// its id, and by nothing else.
///
/// # And who may reach each container
///
/// The identity that runs each container is kept beside it, so that
/// a transfer, which names a container by id, can be held to
/// its rule: the caller must be running it. Nothing else reads it,
/// and an id is still never enumerated.
pub struct Directory {
    entries: Mutex<HashMap<String, Entry>>,
}

/// One running container.
struct Entry {
    /// The identity running the container.
    runner: Arc<Identity>,
    proxy: Handle,
}

impl Directory {
    pub fn new() -> Self {
        Directory {
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// A fresh id.
    pub fn mint() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    /// The container is running, for `runner`: from now until
    /// [`remove`](Self::remove), its runner's transfers
    /// find it.
    pub(crate) async fn insert(&self, id: String, runner: Arc<Identity>, proxy: Handle) {
        let mut entries = self.entries.lock().await;
        entries.insert(id, Entry { runner, proxy });
    }

    /// The run is over: nothing finds it any more.
    pub async fn remove(&self, id: &str) {
        self.entries.lock().await.remove(id);
    }

    /// Whether `identity` is running the container under `id`. `false`
    /// for an id under which nothing is running, indistinguishably:
    /// whether an id exists is not told to a caller that may not reach
    /// it. What a transfer into it asks, and an exposure of it.
    pub async fn runs(&self, id: &str, identity: &Identity) -> bool {
        self.entries
            .lock()
            .await
            .get(id)
            .is_some_and(|entry| &*entry.runner == identity)
    }

    /// The connection to the proxy of the container under `id`, if it is
    /// running.
    pub async fn lookup(&self, id: &str) -> Option<Handle> {
        self.entries.lock().await.get(id).map(|entry| entry.proxy.clone())
    }
}

impl Default for Directory {
    fn default() -> Self {
        Directory::new()
    }
}

impl std::fmt::Debug for Directory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("Directory");
        match self.entries.try_lock() {
            Ok(entries) => debug.field("running", &entries.len()),
            Err(_) => debug.field("running", &"locked"),
        };
        debug.finish()
    }
}
