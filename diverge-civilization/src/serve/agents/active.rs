//! What an agent is doing now.

use crate::containers::AgentRun;
use crate::civilization::Civilization;
use crate::judge::AgentState;
use crate::store::AgentId;

/// The agent's state now, as [`AgentState`] states it: a loop running
/// or an exchange in flight, and its container up. What a list
/// reports, what a filter and a grant's `within` may ask about, and —
/// `active` — what refuses a delete.
pub async fn state(civilization: &Civilization, id: AgentId) -> AgentState {
    state_of(civilization.live.agent_run(id).await.as_deref())
}

/// The state a run makes: none, nothing.
pub fn state_of(run: Option<&AgentRun>) -> AgentState {
    match run {
        Some(run) => AgentState {
            active: run.is_active(),
            deployed: true,
        },
        None => AgentState::default(),
    }
}
