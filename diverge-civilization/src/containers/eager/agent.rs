//! Eager agents: the agents kept running for as long as they are.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::shared::containers::info::Mode;
use tokio::sync::watch;

use super::{Outcome, RETRY, State};
use crate::containers::start;
use crate::civilization::Civilization;
use crate::store::{AgentId, agents};

/// Keep the agent where its image's mode is eager: its [`State`] made
/// if it had none, and its supervisor started on a task of its own,
/// the first start deployed by `first` — [`Cause::Create`] where the
/// agent was just made, [`Cause::Restart`] at the civilization's start. A
/// lazy agent, one kept already, and one whose mode the store cannot
/// say are left as they are: two keeps racing make one state.
pub async fn keep_agent(civilization: &Arc<Civilization>, id: AgentId, first: Cause) {
    let eager = match civilization.store.acquire().await {
        Ok(mut conn) => agents::mode(&mut conn, id).await.ok().flatten() == Some(Mode::Eager),
        Err(_) => false,
    };
    if !eager {
        return;
    }
    let (outcomes, started) = watch::channel(None);
    let (state, made) = civilization.live.keep_eager_agent(id, Arc::new(State::new(first, started))).await;
    if !made {
        return;
    }
    let supervisor = tokio::spawn(supervise_agent(Arc::clone(civilization), id, Arc::clone(&state), outcomes));
    *state.supervisor.lock().await = Some(supervisor.abort_handle());
}

/// Keep the agent no more: its state taken out of the live set and its
/// supervisor stilled, so that nothing starts it again. Its run, if
/// one is up, is left to whoever stops it — the agent's delete, or
/// the civilization's stop. One not kept is nothing to do.
pub async fn unkeep_agent(civilization: &Civilization, id: AgentId) {
    if let Some(state) = civilization.live.remove_eager_agent(id).await
        && let Some(supervisor) = state.supervisor.lock().await.take()
    {
        supervisor.abort();
    }
}

/// Keep the eager agent's container running for as long as the agent
/// is kept, as an eager tool's supervisor keeps its tool. The rules:
///
/// 1. **Started, and started again.** Its container is started — or
///    found running already, whatever started it — and waited on to
///    its end, and started again.
/// 2. **The first start is the keep's.** It is deployed by what kept
///    the agent — the state's `first` — and every start after a run
///    came up is a [`Cause::Restart`].
/// 3. **A start that fails is tried again** after `RETRY`, the
///    eager tools' own.
/// 4. **Every start's outcome is said** on `outcomes`, up once the run
///    is live, or why it failed.
/// 5. **A row that is gone is the agent deleted**, and the supervisor
///    ends.
///
/// The run's end is the run's own to take down — its pump, its stop —
/// and the supervisor waits for it to be gone before it starts the
/// next, so the next start never finds the old run still live. Its
/// idle clock never stops a kept agent: see
/// [`idle`](crate::containers::idle).
pub async fn supervise_agent(civilization: Arc<Civilization>, id: AgentId, state: Arc<State>, outcomes: watch::Sender<Option<Outcome>>) {
    // Rule 2.
    let mut cause = state.first;
    loop {
        // Rule 5.
        let agent = match civilization.store.acquire().await {
            Ok(mut conn) => match agents::by_id(&mut conn, id, false).await {
                Ok(Some(agent)) => agent,
                Ok(None) => return,
                Err(error) => {
                    outcomes.send_replace(Some(Outcome::Failed(error.to_string())));
                    tokio::time::sleep(RETRY).await;
                    continue;
                }
            },
            Err(error) => {
                outcomes.send_replace(Some(Outcome::Failed(error.to_string())));
                tokio::time::sleep(RETRY).await;
                continue;
            }
        };
        // Rule 1.
        match start::agent(&civilization, &agent, cause).await {
            Ok(run) => {
                // Rule 4.
                outcomes.send_replace(Some(Outcome::Up));
                cause = Cause::Restart;
                run.gone().await;
            }
            // Rules 3 and 4.
            Err(error) => {
                outcomes.send_replace(Some(Outcome::Failed(error.to_string())));
                tokio::time::sleep(RETRY).await;
            }
        }
    }
}
