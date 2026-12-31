//! What every answer of one run draws on.

use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::provider::client::Answerers;
use tokio::sync::{Mutex, watch};

use crate::containers::images::Pulls;
use crate::containers::mcp::Served;

use crate::containers::{Inflight, Key, Stamp};
use crate::civilization::Civilization;
use crate::judge::Container;

/// One run's answerer: the four traits on one value.
pub struct Answerer {
    /// The civilization.
    pub civilization: Arc<Civilization>,
    /// The container the run is.
    pub key: Key,
    /// What the container is attested and recorded as: an agent's as
    /// the caller of its tools, and either's as a sender.
    pub stamp: Stamp,
    /// Which container the run is — an agent's or a tool's: whose
    /// template's authorizer answers for it, and whose log keeps its
    /// commands.
    pub container: Container,
    /// The provider the run is on.
    pub provider: Identity,
    /// The tools the run is served.
    pub served: Arc<Mutex<Served>>,
    /// The `images::read` scopes the run's pull opened: released by the
    /// start once the run is answered.
    pub pulls: Arc<Pulls>,
    /// Where a use is noted.
    pub touched: watch::Sender<Instant>,
    /// The MCP exchanges in flight for the run: an agent's own, which
    /// its run takes when it is made. A tool's answerer counts none.
    pub inflight: Arc<Inflight>,
    /// The scopes the container's program has open on its `/civilization`
    /// connections: counted in for each scope's life, and what the
    /// run, which takes this when it is made, is held up by — rule 7
    /// of [`idle_tool`](crate::containers::idle_tool) for a tool's,
    /// and the same hold of [`idle`](crate::containers::idle) for an
    /// agent's.
    pub scopes: Arc<Inflight>,
}

/// The answerers of a run: all four the one [`Answerer`].
pub type Set = Answerers<Answerer, Answerer, Answerer, Answerer>;

impl Answerer {
    /// The four, as the executors take them.
    pub fn set(self: &Arc<Self>) -> Set {
        Answerers {
            oci: Arc::clone(self),
            postgres: Arc::clone(self),
            civilization: Arc::clone(self),
            mcp: Arc::clone(self),
        }
    }

    /// The container was used.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }
}
