//! One run per tool: deployed for the first thing that uses it,
//! held up as [`idle_tool`](super::idle_tool) states, and undeployed by
//! its idle clock `idle_seconds` after the last hold left and its last
//! use.

use std::collections::HashSet;
use std::sync::Arc;

use diverge_sdk::daemon::lifecycle::Cause;

use super::deploy::Mounted;
use super::{ConnectionId, StartError, ToolKey, ToolRun, deploy, eager, start};
use crate::daemon::Daemon;
use crate::store::tools::{self, Where};
use crate::store::agents;

/// The tool's run: deployed now if it was not running,
/// `cause` being what deployed it, and touched if it was. Nothing is
/// held by this: whoever uses the run takes the hold its use is — an
/// [`Inflight`](super::Inflight) guard, a file use, a [`connect`]. The
/// rules, by what the tool is:
///
/// 1. **Running.** The run live under its row is the answer, touched.
/// 2. **Gone.** A row that is not on record is
///    [`StartError::Gone`], and so is a tool of one agent whose agent
///    is not on record.
/// 3. **Another daemon's.** Nothing is run here: this daemon's connect
///    on the other daemon's tool is opened, and is the run.
/// 4. **Eager, with an agent that has it.** It is kept by its
///    supervisor, which starts it: who has it is read anew, and
///    its next start is waited for.
/// 5. **Eager with none, or lazy of the `template` scope.**
///    Deployed alone, with no mount.
/// 6. **Lazy of the `instance` scope, mounting nothing.** Deployed
///    alone, its agent left as it is.
/// 7. **Lazy of the `instance` scope, mounting its agent's files.**
///    Its agent's container is what its mounts are served from, so
///    the agent is started first if it is down — the ordinary start,
///    which deploys every tool the agent has, this one among them if
///    it still has it. Then, in order:
///    the run live under the row is the answer; an agent that no
///    longer has the tool is served it no more, and the answer is
///    [`StartError::Gone`]; otherwise — the agent was up already and
///    the tool had gone idle — it is deployed now, mounting from the
///    agent's run. Its run holds a use on its agent's run for as long
///    as it is up.
pub async fn use_tool(daemon: &Arc<Daemon>, id: ToolKey, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    // Rule 1.
    if let Some(run) = daemon.live.tool_run(id).await {
        run.touch();
        return Ok(run);
    }
    // Rules 2 and 3.
    let found = {
        let mut conn = daemon.store.acquire().await?;
        match tools::where_is(&mut conn, id).await? {
            None => return Err(StartError::Gone),
            Some(Where::Remote) => match tools::remote_by_id(&mut conn, id).await? {
                Some(remote) => return start::remote(daemon, &remote, cause).await,
                None => return Err(StartError::Gone),
            },
            Some(Where::Here) => tools::by_id(&mut conn, id, false).await?,
        }
    };
    let Some(tool) = found else {
        return Err(StartError::Gone);
    };
    if tool.is_eager() {
        eager::held(daemon, id, cause).await;
        // Rule 4.
        if daemon.live.eager_state(id).await.is_some() {
            eager::up(daemon, id).await.map_err(StartError::Run)?;
            return daemon.live.tool_run(id).await.ok_or_else(|| StartError::Run("the eager tool is not running now".to_string()));
        }
        // Rule 5.
        return deploy::tool(daemon, &tool, None, cause).await;
    }
    // Rules 5 and 6.
    if !tool.declared.agent_mounts() {
        return deploy::tool(daemon, &tool, None, cause).await;
    }
    // Rule 7.
    let Some(owner) = tool.owner_agent else {
        return Err(StartError::Gone);
    };
    let agent = {
        let mut conn = daemon.store.acquire().await?;
        agents::by_id(&mut conn, owner, false).await?
    };
    let Some(agent) = agent else {
        return Err(StartError::Gone);
    };
    let agent = start::agent_for(Arc::clone(daemon), agent, Cause::DependencyTool).await?;
    if let Some(run) = daemon.live.tool_run(id).await {
        run.touch();
        return Ok(run);
    }
    let had = {
        let mut conn = daemon.store.acquire().await?;
        match tools::by_id(&mut conn, id, false).await? {
            Some(tool) => tools::holds::of(&mut conn, id, owner).await?.is_some().then_some(tool),
            None => None,
        }
    };
    let Some(tool) = had else {
        return Err(StartError::Gone);
    };
    deploy::tool(daemon, &tool, Some(Mounted::of(&agent)), cause).await
}

/// A connect scope holds the run from now on,
/// until the [`Hold`] handed back is let go — [`Hold::disconnect`] on
/// the scope's end, or the guard dropped however else it ends: the run
/// is told it is held.
pub async fn connect(run: &Arc<ToolRun>, connection: ConnectionId) -> Hold {
    let mut connections = run.connections.lock().await;
    connections.insert(connection);
    held(run, &connections);
    Hold { run: Arc::clone(run), connection: Some(connection) }
}

/// One connect scope's hold on a run, from [`connect`]. A drop cannot
/// wait on the run's lock, so a hold dropped [`disconnect`]s in a task
/// of its own.
pub struct Hold {
    /// The run held.
    run: Arc<ToolRun>,
    /// The scope's number, until it is disconnected.
    connection: Option<ConnectionId>,
}

impl Hold {
    /// The connect scope is over: [`disconnect`], waited for.
    pub async fn disconnect(mut self) {
        if let Some(connection) = self.connection {
            disconnect(&self.run, connection).await;
            self.connection = None;
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let Some(connection) = self.connection.take() else {
            return;
        };
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let run = Arc::clone(&self.run);
            runtime.spawn(async move { disconnect(&run, connection).await });
        }
    }
}

/// The connect scope is over: the run is told whether any connect
/// scope holds it still. A tool whose last scope left is the idle
/// clock's: stopped `idle_seconds` after, unless something holds or
/// uses it meanwhile.
pub async fn disconnect(run: &ToolRun, connection: ConnectionId) {
    let mut connections = run.connections.lock().await;
    connections.remove(&connection);
    held(run, &connections);
}

/// The word that a connect scope holds the run, or none does, kept in
/// step with `connections` under its lock.
fn held(run: &ToolRun, connections: &HashSet<ConnectionId>) {
    run.held.send_replace(!connections.is_empty());
}
