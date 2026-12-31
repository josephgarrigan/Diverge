//! A container the deployer started, and its stop.

use std::sync::Arc;

use crate::protocol::container;
use tokio::process::Child;
use tokio::sync::{Mutex, OnceCell};

use super::Shared;
use crate::host::Held;
use crate::host::tools::podman;
use diverge_sdk::shared::error::Error;

/// A running container: its name in podman, where its proxy answers,
/// and everything its stop gives back.
#[derive(Debug)]
pub struct Container {
    /// The container's name in podman, `diverge-<uuid>`.
    pub(super) name: String,
    /// `ws://127.0.0.1:<port>`, the published port.
    pub(super) address: String,
    /// The id of the image it runs, for the image cache's count.
    pub(super) image: String,
    /// The `disk` and the `memory` it took from the caps, held until
    /// the stop gives them back by dropping them.
    pub(super) caps: Mutex<Option<(Held, Held)>>,
    /// The `podman exec` running the proxy, held so the proxy's life
    /// is the container's and its end is seen; dropped at the stop.
    pub(super) proxy: Mutex<Option<Child>>,
    /// The caps and the image cache to give back to.
    pub(super) shared: Arc<Shared>,
    /// Set by the stop, which happens once.
    pub(super) stopped: OnceCell<()>,
}

impl container::Container for Container {
    fn address(&self) -> &str {
        &self.address
    }

    /// Once: the container removed at once — killed, not asked — the
    /// proxy's exec dropped, and the
    /// disk, the memory and the image's run given back. A refusal
    /// along the way is not reported, since the trait has nowhere to
    /// report one; the container is gone as far as this end can make
    /// it.
    async fn stop(&self) {
        if self.stopped.set(()).is_err() {
            return;
        }
        podman::lift_caps(&[&self.name]).await;
        let _ = podman::podman(["rm", "--force", "--time", "0", &self.name]).await;
        drop(self.proxy.lock().await.take());
        self.shared.images.ended(&self.image).await;
        drop(self.caps.lock().await.take());
    }

    async fn exited(&self) -> Option<i64> {
        podman::exited(&self.name).await
    }

    /// As podman counts it, from outside the container: see
    /// [`podman::memory_usage`].
    async fn memory_usage(&self) -> Result<u64, Error> {
        podman::memory_usage(&self.name).await.map_err(unmeasured)
    }

    /// As podman counts it, from outside the container: see
    /// [`podman::disk_usage`].
    async fn disk_usage(&self) -> Result<u64, Error> {
        podman::disk_usage(&self.name).await.map_err(unmeasured)
    }
}

/// What the protocol puts on the wire for a count podman did not
/// give.
///
/// ```json
/// {"kind":"usage","error":"podman exited with …"}
/// ```
fn unmeasured(error: crate::host::tools::Error) -> Error {
    Error(serde_json::json!({
        "kind": "usage",
        "error": error.to_string(),
    }))
}
