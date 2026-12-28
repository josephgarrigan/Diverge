//! The idle clock: an unused container stopped.

use std::sync::Arc;
use std::time::Instant;

use tokio::sync::watch;

use super::lifecycle::End;
use super::{AgentRun, ToolRun};
use crate::civilization::Civilization;

/// Run the agent's idle clock until the run ends. The rules:
///
/// 0. **An eager agent has no clock.** An agent kept — see
///    [`keep_agent`](super::eager::keep_agent) — is never stopped for
///    being idle: the clock ends at once where the agent is kept when
///    it starts, and ends instead of stopping the run where it has
///    come to be kept by the time the run would be stopped.
/// 1. **What holds the run.** While any of these is so, the clock does
///    not run:
///    - the agent is active — a loop runs in it, or an MCP exchange
///      its own container asked for is in flight;
///    - a message is on its way into it (`pending`: held by
///      the agent's outbox pump from the moment it has the run until
///      the batch is answered, and by each message of the batch until
///      it is echoed, as rule 5 of [`Message`](super::Message)
///      states);
///    - a use is in progress on it — a filetree watch, a download, an
///      upload, a transfer, a command, a terminal,
///      an `agents connect` scope open on it, with or without an
///      exchange in flight;
///    - its own program has a scope open on its civilization connection,
///      whatever the scope asks, an endless stream included: an agent
///      that wants to go idle ends its scopes. A scope makes the
///      agent neither active nor busy;
///    - its setup is not over (`setup`: see
///      [`Holding`](super::Holding), rule 2). A start a message
///      caused keeps the setup's count until the outbox pump holds
///      `pending` in its place, so nothing lies between the two for
///      the clock to look into.
/// 2. **The countdown.** Otherwise, `idle_seconds` after the last use
///    with no use since, the run is stopped. The countdown begins
///    only when nothing holds the run, and begins again from the last
///    touch whenever that becomes so; a hold's end is a touch. The
///    run's coming up is a use: its start touches it as the run is
///    made, however long the start took, so whoever started it has
///    `idle_seconds` to take its hold, as after any other use.
/// 3. **Never under a batch.** The clock never stops a run a batch is
///    going to. Its last look is made under the run's gate lock, and
///    the same step marks the gate `ending`: the outbox pump holds
///    `pending` before it asks for that lock — see
///    [`message`](super::message) — so either the look sees the hold
///    and the run goes on, or the pump finds the gate ending, sends
///    the run nothing, and takes its messages to the next run.
///
/// The pump hears the end and does the rest.
pub async fn idle(civilization: Arc<Civilization>, run: Arc<AgentRun>) {
    // Rule 0.
    if civilization.live.is_kept_agent(run.id).await {
        return;
    }
    let mut active = run.loop_active.subscribe();
    let mut inflight = run.inflight.subscribe();
    let mut pending = run.pending.subscribe();
    let mut files = run.files.subscribe();
    let mut scopes = run.scopes.subscribe();
    let mut setup = run.holding.setup.subscribe();
    let mut touched = run.touched.subscribe();
    loop {
        // Rule 1.
        if *active.borrow() || *inflight.borrow() > 0 || *pending.borrow() > 0 || *files.borrow() > 0 || *scopes.borrow() > 0 || *setup.borrow() > 0 {
            tokio::select! {
                changed = setup.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = active.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = inflight.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = pending.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = files.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = scopes.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
            }
            continue;
        }
        // Rule 2.
        let last = *touched.borrow_and_update();
        let deadline = last + civilization.idle;
        tokio::select! {
            () = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                // Rule 0.
                if civilization.live.is_kept_agent(run.id).await {
                    return;
                }
                // Rule 3.
                let mut gate = run.gate.lock().await;
                if !*active.borrow() && *inflight.borrow() == 0 && *pending.borrow() == 0 && *files.borrow() == 0 && *scopes.borrow() == 0 && *setup.borrow() == 0 && *touched.borrow() == last {
                    gate.ending = true;
                    drop(gate);
                    run.end_as(End::Expected).await;
                    let _ = run.handle.cancel().await;
                    return;
                }
            }
            changed = touched.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = setup.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = active.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = inflight.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = pending.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = files.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            changed = scopes.changed() => {
                if changed.is_err() {
                    return;
                }
            }
        }
    }
}

/// Run a tool's idle clock until the run ends. Every run of a tool has
/// this one clock — lazy or eager, of either scope — and nothing else
/// undeploys a tool for want of use.
///
/// A HOLD stops the clock. The tool is undeployed only when nothing
/// holds it and `idle_seconds` have passed since the last hold ended
/// and since its last use. The holds, each of every kind of tool but
/// where it says otherwise:
///
/// 1. **An agent the tool is served to is in setup past its
///    registration, has a message on its way, or is active** — any
///    of the three, as [`Holding`](super::Holding) states. Served
///    means declared by the agent's latest registration, or listed
///    on the agent's record. An agent that is deployed and
///    is none of the three holds nothing. The tool is deployed with
///    it: an agent's start deploys every tool it is served once its
///    registration is over, and a message for an agent that was up
///    already brings back, before it is delivered, any that had gone
///    down — see [`deploy::served`](super::deploy::served).
/// 2. **An MCP exchange in flight into it**: a tool call, a resource
///    read, a tools list or a resources list, from an agent's
///    container, or as an agent on an `agents connect` scope. An
///    exchange deploys the tool it is put to.
/// 3. **A file tree watch, a download, an upload or a transfer in
///    progress** on it. Each deploys the tool.
/// 4. **A command in progress in it, or a terminal open in it.** Each
///    deploys the tool.
/// 5. **A frontend request or an API request in progress** to it.
///    Each deploys the tool.
/// 6. **A scope the tool's own program has open on its civilization
///    connection**, whatever the request, an endless stream included.
///    It deploys nothing: the tool is up to open it.
/// 7. **Eager only: any agent attached to it, running or not.** The
///    attachment deploys the tool, and while it holds, a run that
///    ends is started again by the tool's supervisor.
///
/// A tool that goes down unasked while rule 1 holds it is started
/// again, and again after a start that failed, until it is up or it
/// holds it no more: see [`revive`](super::revive). An eager tool held
/// by rule 7 is started again by its supervisor.
///
/// None of these makes a tool active: a tool is active only while a
/// tool call or a resource read it was asked is unanswered. A hold
/// that ends starts the countdown from that moment, however long ago
/// the tool was last used; a use that holds nothing — the proxy's
/// word that an exchange began or ended, a frame on the tool's civilization
/// connection — starts it over. When it runs out the run is ended as
/// asked for: the container stopped, and the waiter hears the end and
/// does the rest.
pub async fn idle_tool(civilization: Arc<Civilization>, run: Arc<ToolRun>) {
    let mut holds = Watched::of(&run);
    let mut touched = run.touched.subscribe();
    // When the last hold ended: the run's start, until one has.
    let mut released = Instant::now();
    loop {
        if holds.any() {
            if !holds.changed().await {
                return;
            }
            released = Instant::now();
            continue;
        }
        let last = *touched.borrow_and_update();
        let deadline = last.max(released) + civilization.idle;
        tokio::select! {
            () = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                // Decided under the gate a use claims the run under:
                // a use that claimed it first is a touch seen here, and
                // one that comes after finds the run ending and starts
                // it again — see `ToolRun::claim`.
                if run.end_if_idle(|| !holds.any() && *touched.borrow() == last).await {
                    run.handle.stop().await;
                    return;
                }
            }
            changed = touched.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            alive = holds.changed() => {
                if !alive {
                    return;
                }
            }
        }
    }
}

/// Every hold on one tool's run, watched: what [`idle_tool`] waits on.
struct Watched {
    /// Rule 2: the exchanges in flight into it.
    inflight: watch::Receiver<usize>,
    /// Rules 3 to 5: the uses in progress on it.
    files: watch::Receiver<usize>,
    /// Rule 1: the agents it is served to that hold their tools now.
    agents: watch::Receiver<usize>,
    /// Rule 6: its own open civilization scopes.
    scopes: watch::Receiver<usize>,
    /// Rule 7: whether an agent is attached to it, an eager tool.
    attached: watch::Receiver<bool>,
}

impl Watched {
    /// The run's holds, from now on.
    fn of(run: &ToolRun) -> Watched {
        Watched {
            inflight: run.inflight.subscribe(),
            files: run.files.subscribe(),
            agents: run.holds.agents.subscribe(),
            scopes: run.scopes.subscribe(),
            attached: run.holds.attached.subscribe(),
        }
    }

    /// Whether anything holds the run now.
    fn any(&self) -> bool {
        *self.inflight.borrow() > 0 || *self.files.borrow() > 0 || *self.agents.borrow() > 0 || *self.scopes.borrow() > 0 || *self.attached.borrow()
    }

    /// Wait for any hold to change. `false` once one can change no
    /// more, which is the run gone.
    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.inflight.changed() => changed.is_ok(),
            changed = self.files.changed() => changed.is_ok(),
            changed = self.agents.changed() => changed.is_ok(),
            changed = self.scopes.changed() => changed.is_ok(),
            changed = self.attached.changed() => changed.is_ok(),
        }
    }
}
