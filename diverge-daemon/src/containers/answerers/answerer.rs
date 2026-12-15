//! What every answer of one run draws on.

use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::agent_log::Identity;
use diverge_sdk::provider::client::Answerers;
use tokio::sync::{Mutex, watch};

use crate::containers::fuse::Mounts;
use crate::containers::images::Pulls;
use crate::containers::mcp::Served;
use diverge_sdk::shared::mcp::attestation;

use crate::containers::{Holding, Inflight, Key};
use crate::daemon::Daemon;
use crate::judge::Container;
use crate::store::ToolId;
use diverge_sdk::shared::permission::Grant;

/// Where a run's registration is: what the program's own asks of the
/// daemon wait on. See [`Answerer::settled`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    /// Not answered yet: the provider has not asked, or the daemon is
    /// still deploying what the program declared.
    Pending,
    /// Answered: the permissions are held, and every dependency is on
    /// record and deployed as [`deploy`](crate::containers::deploy)
    /// states.
    Settled,
    /// Refused: the run is failing with it.
    Failed,
}

/// One run's answerer: the seven traits on one value.
pub struct Answerer {
    /// The daemon.
    pub daemon: Arc<Daemon>,
    /// The container the run is.
    pub key: Key,
    /// The agent the run is, as the daemon attests it under `_meta` on
    /// every MCP call it sends outward for it: a caller of the agent
    /// kind. None for a tool's run, which serves no tool and calls
    /// nothing outward.
    pub caller: Option<attestation::Caller>,
    /// The container as a sender.
    pub sender: Creator,
    /// Which container the run is — an agent's or a tool's: what its
    /// `attached` and `self` grants reach,
    /// and whose log keeps its commands.
    pub container: Container,
    /// What the container's program declared at its registration it
    /// may ask of the daemon: empty until it registers, and still empty
    /// for a program that declared none, every request of which is
    /// refused. What its `/daemon` connections are served under, and
    /// what the start records on the container's row once the run is
    /// up.
    pub permissions: Mutex<Vec<Grant>>,
    /// The provider the run is on: where the container's own paths
    /// are served from, for its dependencies.
    pub provider: Identity,
    /// The mounts the run serves.
    pub mounts: Arc<Mounts>,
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
    /// The uses in progress on the run: an agent's own, which its run
    /// takes when it is made, and which a tool that mounts
    /// the agent's files is counted in for as long as it is up. A
    /// tool's answerer counts none.
    pub files: Arc<Inflight>,
    /// The scopes the container's program has open on its `/daemon`
    /// connections: counted in for each scope's life, and what the
    /// run, which takes this when it is made, is held up by — rule 7
    /// of [`idle_tool`](crate::containers::idle_tool) for a tool's,
    /// and the same hold of [`idle`](crate::containers::idle) for an
    /// agent's.
    pub scopes: Arc<Inflight>,
    /// An agent's hold on the tools it is served, which its run takes
    /// when it is made: begun here, at the registration, once what
    /// the program declared is on record — see [`Holding`]. A tool's
    /// answerer holds none.
    pub holding: Arc<Holding>,
    /// The eager tools an agent's registration declared, once its
    /// dependencies were deployed: `None` until then, and still
    /// `None` for a program that declared nothing, which is never
    /// asked about. What the start settles the agent's attachments
    /// by.
    pub kept: Mutex<Option<Vec<ToolId>>>,
    /// Where the run's registration is: `Pending` from the run's
    /// first moment, and `Settled` or `Failed` once and for the rest
    /// of the run. What [`settled`](Self::settled) waits on.
    pub registration: watch::Sender<Registration>,
}

/// The answerers of a run: all six the one [`Answerer`].
pub type Set = Answerers<Answerer, Answerer, Answerer, Answerer, Answerer, Answerer>;

impl Answerer {
    /// The six, as the executors take them.
    pub fn set(self: &Arc<Self>) -> Set {
        Answerers {
            oci: Arc::clone(self),
            registrar: Arc::clone(self),
            postgres: Arc::clone(self),
            daemon: Arc::clone(self),
            mcp: Arc::clone(self),
            fuse: Arc::clone(self),
        }
    }

    /// Wait for the run's registration to be answered: whether it was
    /// settled. The rules:
    ///
    /// 1. **What waits.** Every ask the container's program makes of
    ///    the daemon by its own doing: a `/daemon` connection, before
    ///    it is served, and an MCP exchange over the served tools,
    ///    before it is answered. A program that asks the moment it has
    ///    answered `/register` is ahead of the daemon, which has yet
    ///    to hold its permissions, write its dependencies' records
    ///    and deploy them; without the wait it is served under no
    ///    grant, finds no record of a tool it just declared, and is
    ///    listed no tool.
    /// 2. **What it waits for.** The registration answered, and
    ///    nothing past it. From there the permissions are held, every
    ///    declared tool is on record and attached, the agent's own
    ///    lazy tools and its eager tools are up, and a shared lazy
    ///    tool still starting is waited for as any tool that is down
    ///    is.
    /// 3. **Refused is no.** A registration that failed fails the
    ///    run, and nothing is served for it.
    /// 4. **A program that declares nothing is never asked about.**
    ///    A provider makes the registration ask only where the
    ///    program declared a dependency or a permission. Where it
    ///    declared neither, no ask comes, and the wait ends when the
    ///    run is answered instead: see [`answered`](Self::answered).
    /// 5. **No registration, no answer.** A program that asks before
    ///    it has answered `/register`, and answers `/register` only
    ///    once that ask is answered, waits on itself and is never
    ///    answered: the run does not start. Before this wait such an
    ///    ask was served under no grant, and was refused.
    pub async fn settled(&self) -> bool {
        let mut registration = self.registration.subscribe();
        match registration.wait_for(|registration| *registration != Registration::Pending).await {
            Ok(registration) => *registration == Registration::Settled,
            Err(_) => false,
        }
    }

    /// The run was answered, with its id or with an error: whatever
    /// waits on the registration waits no longer. The rules:
    ///
    /// 1. **A registration ask, where there is one, comes before the
    ///    run's answer**, and has settled the registration already:
    ///    nothing is changed here.
    /// 2. **Where none came**, the program declared nothing, and
    ///    there was nothing to hold or to deploy: the registration is
    ///    settled where the run was answered with its id, and failed
    ///    where it was answered with an error.
    ///
    /// Called by every start, once, as soon as the run is answered.
    pub fn answered(&self, started: bool) {
        self.registration.send_if_modified(|registration| {
            if *registration != Registration::Pending {
                return false;
            }
            *registration = match started {
                true => Registration::Settled,
                false => Registration::Failed,
            };
            true
        });
    }

    /// The container was used.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }
}
