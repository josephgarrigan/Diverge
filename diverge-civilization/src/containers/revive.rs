//! A tool that went down under a hold, started again.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::{Cause, Reason};
use tokio::sync::watch;

use super::deploy;
use super::eager::RETRY;
use super::lifecycle::End;
use super::{ToolKey, ToolRun};
use crate::civilization::Civilization;
use crate::store::tools;

/// The tool's run `run` has ended and been taken down: where it ended
/// unasked while something still holds the tool, the tool is started
/// again, and kept being started until it is up or nothing holds it —
/// what an eager tool's supervisor does for a tool an agent is
/// attached to, and an eager agent's for its agent, done for a lazy
/// tool for as long as it is held. The rules:
///
/// 1. **Only an end nobody asked for.** A run stopped as asked — gone
///    idle, its record deleted — stays down, and so does every run at the civilization's
///    own stop.
/// 2. **Only while it is held from outside its run**: while an agent
///    the tool is served to holds its tools — in setup, with a message
///    on its way, or active: the count of rule 1 of
///    [`idle_tool`](super::idle_tool). Every other hold is the run's
///    own, and ended with it. A tool nothing holds is meant to be
///    down, and is left down: the retry ends the moment the last hold
///    leaves.
/// 3. **Started at once, and again after a failure.** The tool is
///    started as soon as its run is down, its cause `restart`; a start
///    that fails is tried again after the pause every supervisor here
///    takes ([`RETRY`]), for as long as rule 2 holds.
/// 4. **Not a kept tool's.** An eager tool that is kept has its
///    supervisor, which starts it again by itself.
/// 5. **Up by any hand ends it.** A run found live — another use
///    started the tool meanwhile — is the retry over.
/// 6. **The agents hear.** Every running agent the tool is served to
///    is told a served tool started, which is what brings back its
///    relay of the tool's notifications.
pub async fn after(civilization: Arc<Civilization>, run: &ToolRun) {
    // Rule 1.
    match run.end().await {
        End::Expected | End::Unexpected(Reason::CivilizationStopped) => return,
        End::Unexpected(_) => {}
    }
    revive(&civilization, run.id).await;
}

/// Rules 2 to 6 of [`after`].
async fn revive(civilization: &Arc<Civilization>, key: ToolKey) {
    let holds = civilization.live.holds(key).await;
    let mut held = holds.agents.subscribe();
    loop {
        // Rule 2.
        if *held.borrow_and_update() == 0 {
            break;
        }
        // Rules 4 and 5.
        if civilization.live.tool_run(key).await.is_some() || civilization.live.eager_state(key).await.is_some() {
            break;
        }
        // Rule 3.
        match start(civilization, key).await {
            Started::Up => {
                // Rule 6.
                hear(civilization, key).await;
                break;
            }
            Started::Gone => break,
            Started::Failed => {
                tokio::select! {
                    () = tokio::time::sleep(RETRY) => {}
                    () = unheld(&mut held) => break,
                }
            }
        }
    }
    drop(held);
    drop(holds);
    civilization.live.release_holds(key).await;
}

/// Every running agent the tool is served to told that a run of it
/// started, which is what brings back its relay of the tool's
/// notifications.
pub(super) async fn hear(civilization: &Civilization, key: ToolKey) {
    for agent in civilization.live.agent_runs().await {
        let served = agent.served.lock().await;
        if served.entry(key).is_some() {
            served.started();
        }
    }
}

/// Resolves once nothing holds the tool from outside its run.
async fn unheld(held: &mut watch::Receiver<usize>) {
    while *held.borrow_and_update() > 0 {
        if held.changed().await.is_err() {
            return;
        }
    }
}

/// One start's outcome, as the retry acts on it.
enum Started {
    /// The tool's run is up.
    Up,
    /// The tool is not this retry's to start: its row is gone.
    Gone,
    /// The store could not be read, or the container would not start:
    /// tried again after [`RETRY`].
    Failed,
}

/// One start of a held tool's container: rule 3 of [`after`].
async fn start(civilization: &Arc<Civilization>, key: ToolKey) -> Started {
    let tool = match civilization.store.acquire().await {
        Ok(mut conn) => tools::by_id(&mut conn, key, false).await,
        Err(error) => Err(error),
    };
    let tool = match tool {
        Ok(Some(tool)) => tool,
        Ok(None) => return Started::Gone,
        Err(_) => return Started::Failed,
    };
    match deploy::tool(civilization, &tool, Cause::Restart).await {
        Ok(_) => Started::Up,
        Err(_) => Started::Failed,
    }
}
