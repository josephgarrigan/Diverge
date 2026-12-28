//! A tool an agent's record comes to list, or lists no more, while
//! the agent runs: its served set kept in step, and the agent told
//! its tool list changed.

use std::sync::Arc;

use super::mcp::{How, Kind};
use super::{AgentRun, ToolKey, ToolRun};
use crate::civilization::Civilization;

/// The running agent holds the tool from now, where it holds its
/// tools — in setup, a message on its way, or active — and does not
/// hold this one already: taken before the tool is deployed for the
/// agent, so that the run that comes up is held from its first
/// instant. See [`Holding`](super::Holding).
pub async fn hold(civilization: &Civilization, agent: &AgentRun, tool: ToolKey) {
    let mut holding = agent.holding.held.lock().await;
    if let Some(held) = holding.as_mut()
        && !held.contains_key(&tool)
    {
        held.insert(tool, civilization.live.hold_agent(tool).await);
    }
}

/// The hold [`hold`] took is let go: the tool the agent was to be
/// served did not come up, and is served to it by nothing.
pub async fn unhold(civilization: &Civilization, agent: &AgentRun, tool: ToolKey) {
    let let_go = agent.holding.held.lock().await.as_mut().and_then(|held| held.remove(&tool));
    if let_go.is_some() {
        drop(let_go);
        civilization.live.release_holds(tool).await;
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

/// The running agent's record lists `tools` no more, by a taking
/// [`leave`](super::mcp::Served::leave) allowed: it is served none of
/// them from this one instant and hears its tool list changed, but for
/// one its program declares, which it has still. For each that left,
/// the agent's hold on it is let go, and the tool's run, if one is up,
/// is used as of now, so that its idle clock counts from here; nothing
/// of the run is stopped here. Those that left.
pub async fn unlisted(civilization: &Arc<Civilization>, agent: &AgentRun, tools: &[ToolKey]) -> Vec<ToolKey> {
    let (left, let_go) = {
        let mut holding = agent.holding.held.lock().await;
        let left = agent.served.lock().await.left(tools);
        let let_go: Vec<_> = match holding.as_mut() {
            Some(held) => left.iter().filter_map(|tool| held.remove(tool).map(|hold| (*tool, hold))).collect(),
            None => Vec::new(),
        };
        (left, let_go)
    };
    for (tool, hold) in let_go {
        drop(hold);
        if let Some(run) = civilization.live.tool_run(tool).await {
            run.touch();
        }
        civilization.live.release_holds(tool).await;
    }
    left
}
