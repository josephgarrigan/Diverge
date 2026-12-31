//! Keeping a tool's log as the civilization routes into the tool.
//!
//! The rules, as [`tool_log::Item`] states them, kept through the
//! run's [`lifecycle`]:
//!
//! 1. An ask is kept by [`begin`] before the tool is asked, and only on
//!    a deployed run's log — [`lifecycle::begin`] — and its answer by
//!    [`end`] once the tool answers or fails to, naming the ask by its
//!    index. An answer that is the run going down
//!    keeps nothing: the run's `undeployed` answers the ask as
//!    interrupted.
//! 2. `begin` keeps `active` first when no ask is open, and `end` keeps
//!    `inactive` after the answer that leaves none; the tool is marked
//!    working, its `last_active` kept and its list told, on exactly
//!    those two, and on an `undeployed` that closed it working.
//! 3. [`note`] keeps a notification or an error, and moves nothing.
//! 4. A log that cannot be written now fails nothing it records: the
//!    ask, its answer or the note waits in the log's queue, and is
//!    written when it can be — see [`Live`](crate::logs::Live).
//!
//! [`session()`] is rule 3's notifications: one reader of what the tool
//! sends on each caller's MCP session, started at that session's first
//! use, so each notification is kept once, naming whom it reached. A
//! session's reader lives no longer than the session: see
//! [`end_session`] and [`forget_agent`]; and a session that ends is
//! closed in its tool as well: see [`close_session`].

use std::sync::Arc;

use diverge_sdk::civilization::tool_log;
use diverge_sdk::wire::encode::json_fits;
use futures_util::StreamExt as _;
use diverge_sdk::civilization::key;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::mcp::attestation::{self, Caller};
use diverge_sdk::shared::mcp::session;

use super::lifecycle::{self, Answer, Ask};
use super::{CallerStamp, ToolKey, ToolRun};
use crate::civilization::Civilization;
use crate::logs;

/// Rules 1, 2 and 4: keep `ask` on `run`'s log, after `active` if
/// nothing was open; what it is known by, or `None` when it was not
/// kept: the run has ended.
pub async fn begin(civilization: &Civilization, run: &ToolRun, ask: tool_log::Item, kind: Ask) -> Option<u64> {
    let (known, began) = lifecycle::begin(&civilization.logs, &run.log, run.epoch, ask, kind).await?;
    if began {
        working(civilization, run.id, true).await;
    }
    Some(known)
}

/// Rules 1, 2 and 4: keep the answer to the ask at `ask`, and
/// `inactive` when none is left open. An ask `begin` did not keep has
/// no answer kept.
pub async fn end(civilization: &Civilization, run: &ToolRun, ask: Option<u64>, answer: Answer<tool_log::Item>) {
    let Some(ask) = ask else {
        return;
    };
    if lifecycle::end(&civilization.logs, &run.log, run.epoch, ask, answer).await {
        working(civilization, run.id, false).await;
    }
}

/// The tool began or ceased working: marked so, now kept as its
/// `last_active`, and its list told. A time that cannot be kept fails
/// nothing.
pub async fn working(civilization: &Civilization, key: ToolKey, busy: bool) {
    civilization.live.set_busy(key, busy).await;
    if let Ok(mut conn) = civilization.store.acquire().await {
        let now = chrono::Utc::now();
        let _ = crate::store::tools::set_active(&mut conn, key, now).await;
    }
    civilization.live.changed(crate::civilization::Kind::Tools);
}

/// Rules 3 and 4: keep `item` — a notification, an error, a command.
pub async fn note(civilization: &Civilization, key: ToolKey, item: tool_log::Item) {
    let log = civilization.live.tool_log(&civilization.logs, &civilization.store, key).await;
    lifecycle::note(&civilization.logs, &log, item, None).await;
}

/// The tool is deleted: its live log forgotten, which drops what waits
/// in it and ends every watch on it, and then its log removed. A log that cannot be removed is
/// left where it lies; the tool is gone either way.
pub async fn forget(civilization: &Civilization, key: ToolKey) {
    civilization.live.end_tool_log(&civilization.logs, key).await;
    let _ = logs::remove(&civilization.store, key).await;
}

/// An error in the civilization's words, as the log keeps it.
pub fn words(error: &str) -> diverge_sdk::shared::error::Error {
    diverge_sdk::shared::error::Error(serde_json::Value::String(error.to_string()))
}

/// Rule 3: the first time `caller`'s session is used on the run, keep
/// every notification the tool sends on it, naming `caller` as it is
/// called then, until its
/// stream ends — the reader kept in the run's `sessions` under the
/// session's key, so the session's end ([`end_session`]), its agent's
/// deletion ([`forget_agent`]) and the run's end each end it.
pub async fn session(civilization: &Arc<Civilization>, run: &Arc<ToolRun>, caller: &CallerStamp) {
    let mut sessions = run.sessions.lock().await;
    let key = session::key(&caller.attestation());
    if sessions.contains_key(&key) {
        return;
    }
    let civilization = Arc::clone(civilization);
    let tapped = Arc::clone(run);
    let to = caller.clone();
    let task = tokio::spawn(async move {
        let Ok(mut stream) = tapped.handle.notifications(&to.attestation()).await else {
            return;
        };
        while let Some(Ok(notification)) = stream.next().await {
            // One over the limit, which was not sent, or is not kept.
            let Some(notification) = notification.filter(json_fits) else {
                continue;
            };
            let notification = serde_json::to_value(&notification).unwrap_or(serde_json::Value::Null);
            let item = tool_log::Item::Notification(tool_log::Notification { to: to.attestation(), notification });
            note(&civilization, tapped.id, item).await;
        }
    });
    sessions.insert(key, task.abort_handle());
}

/// `caller`'s session on the run is over — the agent it is of has the
/// tool no more: its key forgotten and its reader ended,
/// and whether the key was there handed back. The one place a session
/// leaves a run's `sessions`, beside the run's end and
/// [`forget_agent`].
pub async fn end_session(run: &ToolRun, caller: &Caller) -> bool {
    let reader = run.sessions.lock().await.remove(&session::key(caller));
    match reader {
        Some(reader) => {
            reader.abort();
            true
        }
        None => false,
    }
}

/// `caller`'s session closed in the tool, on a task of its own. The
/// rules:
///
/// 1. The close is sent through the run's handle
///    ([`ToolHandle::close_session`](super::ToolHandle::close_session)) to the tool's container proxy.
/// 2. Nothing waits for it: the task ends with the answer, or with the
///    run's scope, which ends the channel under it, so a proxy that
///    never answers holds no teardown and no task past the run.
/// 3. Its failure is let go: a session the close did not reach ends
///    with the container, and nothing of the civilization's depends on it.
pub fn close_session(run: &Arc<ToolRun>, caller: &Caller) {
    let run = Arc::clone(run);
    let caller = caller.clone();
    tokio::spawn(async move {
        let _ = run.handle.close_session(&caller).await;
    });
}

/// The agent is deleted: its session on every tool running now
/// forgotten, each reader ended, and each session the agent used
/// closed in its tool ([`close_session`]). The session's key names the
/// agent's key alone, so the image it is built with here is none.
pub async fn forget_agent(civilization: &Civilization, agent: key::Agent) {
    let caller = Caller::Agent(attestation::Agent { image: Image { digest: String::new(), references: Vec::new() }, key: agent });
    let runs = civilization.live.tool_runs().await;
    for run in runs {
        if end_session(&run, &caller).await {
            close_session(&run, &caller);
        }
    }
}

/// The run is over: every session's reader ended, and the sessions
/// forgotten.
pub async fn end_sessions(run: &ToolRun) {
    for (_, reader) in run.sessions.lock().await.drain() {
        reader.abort();
    }
}
