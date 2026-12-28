//! The civilization stopping: every supervisor stilled.

use crate::civilization::Civilization;

/// Still every eager tool's and every eager agent's supervisor, so that
/// no run stopped at the civilization's end is started again. The runs
/// themselves are stopped with every other run; the eager tools and
/// agents come back at the next boot.
pub async fn stop_all(civilization: &Civilization) {
    for state in civilization.live.eager_states().await.into_iter().chain(civilization.live.eager_agent_states().await) {
        if let Some(supervisor) = state.supervisor.lock().await.take() {
            supervisor.abort();
        }
    }
}
