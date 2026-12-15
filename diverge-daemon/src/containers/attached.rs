//! A tool an agent's record comes to list, or lists no more, while
//! the agent runs: its served set kept in step, and the agent told
//! its tool list changed.

use std::sync::Arc;

use super::mcp::{How, Kind};
use super::{AgentRun, ToolKey, ToolRun};
use crate::daemon::Daemon;

/// The running agent holds the tool from now, where it holds its
/// tools — in setup, a message on its way, or active — and does not
/// hold this one already: taken before the tool is deployed for the
/// agent, so that the run that comes up is held from its first
/// instant. See [`Holding`](super::Holding).
pub async fn hold(daemon: &Daemon, agent: &AgentRun, tool: ToolKey) {
    let mut holding = agent.holding.held.lock().await;
    if let Some(held) = holding.as_mut()
        && !held.contains_key(&tool)
    {
        held.insert(tool, daemon.live.hold_agent(tool).await);
    }
}

/// The hold [`hold`] took is let go: the tool the agent was to be
/// served did not come up, and is served to it by nothing.
pub async fn unhold(daemon: &Daemon, agent: &AgentRun, tool: ToolKey) {
    let let_go = agent.holding.held.lock().await.as_mut().and_then(|held| held.remove(&tool));
    if let_go.is_some() {
        drop(let_go);
        daemon.live.release_holds(tool).await;
    }
}

/// The running agent's record lists the tool, whose run is `run`, up:
/// it is served from this instant, of `kind`, and named by its run's
/// name, which is what tells the agent its tool list changed. One the
/// agent's program declares already is served as it was, and listed
/// as well.
pub async fn listed(agent: &AgentRun, tool: ToolKey, template: &str, kind: Kind, run: &ToolRun) {
    let mut served = agent.served.lock().await;
    served.insert(tool, template, kind, How::Listed);
    served.started();
    served.name(tool, &run.name);
}

/// The running agent's record lists the tool no more, by a taking
/// [`leave`](super::mcp::Served::leave) allowed: it is served the tool
/// no more from this instant and hears its tool list changed, unless
/// its program declares the tool, when it has it still. Where it left,
/// the agent's hold on it is let go, and the tool's run, if one is up,
/// is used as of now, so that its idle clock counts from here; nothing
/// of the run is stopped here. Whether it left.
pub async fn unlisted(daemon: &Arc<Daemon>, agent: &AgentRun, tool: ToolKey) -> bool {
    let (left, let_go) = {
        let mut holding = agent.holding.held.lock().await;
        let left = agent.served.lock().await.left(tool);
        let let_go = if left { holding.as_mut().and_then(|held| held.remove(&tool)) } else { None };
        (left, let_go)
    };
    if let_go.is_some() {
        drop(let_go);
        if let Some(run) = daemon.live.tool_run(tool).await {
            run.touch();
        }
        daemon.live.release_holds(tool).await;
    }
    left
}
