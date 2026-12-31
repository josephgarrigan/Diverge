//! Ending a run, and what is done when one has ended.

use std::sync::Arc;

use chrono::Utc;
use diverge_sdk::civilization::lifecycle::Reason;

use super::lifecycle::{self, End};
use super::{AgentRun, Key, ToolRun, eager, tool_log};
use crate::civilization::{Civilization, Kind};
use crate::store::{AgentId, agents};

/// The agent's row is gone. Its start, if one is made now, is given up;
/// and its run, if one is up, stopped as asked: the container is told
/// to stop, and the pump hears the end.
pub async fn stop_agent(civilization: &Civilization, id: AgentId) {
    civilization.live.deleted(Key::Agent(id)).await;
    if let Some(run) = civilization.live.agent_run(id).await {
        run.end_as(End::Expected).await;
        let _ = run.handle.cancel().await;
    }
}

/// [`ended_agent`] in a task of its own. The end of a run is never
/// taken in one of the run's own tasks — the pump, a waiter — since
/// the end aborts every one of them: so the pump, hearing the end,
/// hands it here and returns.
pub fn end_agent(civilization: Arc<Civilization>, run: Arc<AgentRun>) {
    tokio::spawn(async move { ended_agent(&civilization, run).await });
}

/// [`ended_tool`] in a task of its own, as [`end_agent`]: what a
/// tool's pump hands its run's end to. A tool that went down unasked
/// while something still holds it is then started again — see
/// [`revive::after`](super::revive::after).
pub fn end_tool(civilization: Arc<Civilization>, run: Arc<ToolRun>) {
    tokio::spawn(async move {
        ended_tool(&civilization, Arc::clone(&run)).await;
        super::revive::after(civilization, &run).await;
    });
}

/// The agent's run has ended, however it did: forgotten as live, its
/// tasks ended — never the task this runs in: see [`end_agent`] — the
/// log told it went down, with the reason the run's [`End`] gives and
/// whether it was working, before anything else; its hold on every
/// tool it was served let go, and each
/// left to its own holds and its idle
/// clock; and the provider's capacity asked again,
/// since the run's reservation is freed. Done once, and only for the
/// run live under the agent: a second call for one run, or a late one
/// for a run a newer one replaced, does nothing.
pub async fn ended_agent(civilization: &Civilization, run: Arc<AgentRun>) {
    if !civilization.live.remove_agent_if(&run).await {
        return;
    }
    down_agent(civilization, run).await;
}

/// A start that failed once its agent's run was made — its container
/// open, perhaps its `deployed` kept — undone as
/// any run's end takes it down: the container told to stop, and the
/// run taken down as [`ended_agent`] takes one, `live` saying whether
/// it was entered as live yet. The one undo every such failure goes
/// through.
pub async fn undo_agent(civilization: &Civilization, run: Arc<AgentRun>, live: bool) {
    run.end_as(End::Expected).await;
    let _ = run.handle.cancel().await;
    if live {
        ended_agent(civilization, run).await;
    } else {
        down_agent(civilization, run).await;
    }
}

/// What [`ended_agent`] does once the run is no longer live, or never
/// was; and last, the word that the run is gone, which the agent's
/// outbox pump waits for before it starts the next — see
/// [`AgentRun::gone`] — so a run is started only once the one before
/// it is down whole.
async fn down_agent(civilization: &Civilization, run: Arc<AgentRun>) {
    for task in run.tasks.lock().await.drain(..) {
        task.abort();
    }
    // Rule 4 of `Message`: the run's pump is ended, so nothing more is
    // echoed, and every message not echoed is told so now.
    run.messages.lock().await.clear();
    let end = run.end().await;
    lifecycle::undeployed(&civilization.logs, &run.log, run.epoch, end.reason()).await;
    run.loop_active.send_replace(false);
    // Whatever the run still counted — a setup, a message on its way —
    // its hold on its tools is over with it.
    drop(run.arrival.lock().await.take());
    run.holding.forget(civilization).await;
    if let Ok(mut conn) = civilization.store.acquire().await {
        let _ = agents::set_deployed(&mut conn, run.id, &run.provider, Utc::now()).await;
    }
    civilization.live.changed(Kind::Agents);
    civilization.live.nudge_capacity(&run.provider);
    run.ended.send_replace(true);
}

/// The tool's run has ended: forgotten as live, its tasks ended —
/// never the task this runs in: see [`end_tool`] — the log told it
/// went down, with the reason the run's [`End`] gives, the open asks
/// answered interrupted first, and the tool marked not working when it
/// was; the
/// word that it ended said; a record's told where and when it
/// last ran; its place in every served set kept for the next run,
/// which the next use deploys, or an eager tool's supervisor while any
/// agent is attached; its holds forgotten where they hold nothing.
/// Every session's notifications reader is ended, and the tool marked
/// working no more, whatever its log said. Done once, and only for the
/// run live under its key, as [`ended_agent`].
pub async fn ended_tool(civilization: &Civilization, run: Arc<ToolRun>) {
    if !civilization.live.remove_tool_if(&run).await {
        return;
    }
    down_tool(civilization, run).await;
}

/// A start that failed once its tool's run was made, undone as
/// [`undo_agent`] undoes an agent's: the container told to stop, and
/// the run taken down as [`ended_tool`] takes one.
pub async fn undo_tool(civilization: &Civilization, run: Arc<ToolRun>, live: bool) {
    run.end_as(End::Expected).await;
    run.handle.stop().await;
    if live {
        ended_tool(civilization, run).await;
    } else {
        down_tool(civilization, run).await;
    }
}

/// What [`ended_tool`] does once the run is no longer live, or never
/// was.
async fn down_tool(civilization: &Civilization, run: Arc<ToolRun>) {
    civilization.live.set_busy(run.id, false).await;
    for task in run.tasks.lock().await.drain(..) {
        task.abort();
    }
    tool_log::end_sessions(&run).await;
    let end = run.end().await;
    if lifecycle::undeployed(&civilization.logs, &run.log, run.epoch, end.reason()).await {
        tool_log::working(civilization, run.id, false).await;
    }
    run.ended.send_replace(true);
    if let Ok(mut conn) = civilization.store.acquire().await {
        let _ = crate::store::tools::set_deployed(&mut conn, run.id, Utc::now()).await;
    }
    civilization.live.release_holds(run.id).await;
    civilization.live.changed(Kind::Tools);
    civilization.live.nudge_capacity(&run.provider);
}

/// The civilization stops: every eager tool's supervisor stilled first, so
/// that no run comes back, then every run told to stop and taken
/// down now, without waiting on the provider.
pub async fn stop_all(civilization: &Civilization) {
    eager::stop_all(civilization).await;
    for run in civilization.live.agent_runs().await {
        run.end_as(End::Unexpected(Reason::CivilizationStopped)).await;
        let _ = run.handle.cancel().await;
        ended_agent(civilization, run).await;
    }
    for run in civilization.live.tool_runs().await {
        run.end_as(End::Unexpected(Reason::CivilizationStopped)).await;
        run.handle.stop().await;
        ended_tool(civilization, run).await;
    }
}
