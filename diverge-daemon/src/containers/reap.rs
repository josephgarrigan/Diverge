//! A tool nothing has any more, removed.

use std::sync::Arc;

use sqlx::PgConnection;

use super::{ToolKey, eager, tool_log};
use crate::daemon::{Daemon, Kind};
use crate::database;
use crate::store::{self, agents, tools};

/// Remove, in the caller's transaction, every tool of `templates` that
/// nothing has, and answer which went: what every change to who has a
/// tool is followed by. The caller commits, and then tells [`gone`].
/// The rules:
///
/// 1. **A tool is had three ways.** An agent's last registration
///    declared it; an agent's record lists it — each a hold of that
///    agent's on record; or a connect scope is open on it, counted on
///    the tool while the daemon runs. A tool had none of the three
///    ways is removed. No request removes one, and nothing else does
///    but its owning agent's delete.
/// 2. **Under the template's lock.** Every template is locked first,
///    in the one order — [`lock_all`](tools::lock_all) — and each
///    tool's holds and its connects are read under it. What makes a
///    tool, what gives an agent one and what opens a connect on one
///    all take the same lock before they count themselves in, so a
///    tool is either had before it is looked at here, or gone before
///    anything can come to have it.
/// 3. **Whatever it is.** A tool of this daemon of either scope, and
///    another daemon's tool that the last agent to list it lists no
///    more.
/// 4. **Its own compartment goes with it.** A tool an agent owns has
///    an `instance` compartment of the database, which is taken off
///    record in this transaction and dropped once it commits. A
///    template's compartment is the template's, and stays.
/// 5. **The template stays.** Removing a template's last tool removes
///    nothing of the template: only its own delete does.
pub async fn reap(daemon: &Daemon, conn: &mut PgConnection, templates: &[String]) -> Result<Vec<ToolKey>, store::Error> {
    // Rule 2.
    tools::lock_all(conn, templates).await?;
    let mut sorted: Vec<&String> = templates.iter().collect();
    sorted.sort();
    sorted.dedup();
    let mut removed = Vec::new();
    for template in sorted {
        for tool in tools::of_template(conn, template, true).await? {
            if had(daemon, conn, tool.id).await? {
                continue;
            }
            // Rule 4.
            let owner = match tool.owner_agent {
                Some(owner) => agents::by_id(conn, owner, false).await?,
                None => None,
            };
            if let Some(instance) = database::instance_of_tool(&tool, owner.as_ref()) {
                database::remove(daemon, conn, &instance).await?;
            }
            tools::delete(conn, tool.id).await?;
            removed.push(tool.id);
        }
        // Rule 3.
        for tool in tools::remote_of_template(conn, template).await? {
            if had(daemon, conn, tool.id).await? {
                continue;
            }
            tools::delete(conn, tool.id).await?;
            removed.push(tool.id);
        }
    }
    Ok(removed)
}

/// Rule 1 of [`reap`]: whether anything has the tool.
async fn had(daemon: &Daemon, conn: &mut PgConnection, tool: ToolKey) -> Result<bool, store::Error> {
    Ok(tools::holds::held(conn, tool).await? || daemon.live.tool_connected(tool).await)
}

/// What follows a [`reap`] whose transaction committed, `removed`
/// being what it took: the compartments it took off record are
/// dropped; each tool is retired — its keeping ended where it was an
/// eager tool kept, and its run, if one is up, stopped, since its row
/// is gone — and its log forgotten; and what the tools exposed is
/// wanted no more. With none removed, nothing is done.
pub async fn gone(daemon: &Arc<Daemon>, removed: Vec<ToolKey>) {
    if removed.is_empty() {
        return;
    }
    // A drop that fails stays to be dropped, and the next one, or the
    // next start, finishes it.
    let _ = database::drop_pending(&daemon.store, &daemon.database).await;
    for key in &removed {
        eager::retire(daemon, *key).await;
        tool_log::forget(daemon, *key).await;
    }
    crate::exposures::sync(daemon).await;
    daemon.live.changed(Kind::Tools);
    daemon.live.changed(Kind::PostgresCompartments);
}

/// [`reap`] in a transaction of its own, and [`gone`] after it: for
/// whoever changed nothing on record and only stopped having a tool —
/// a connect scope that ended. A store that cannot be written leaves
/// the tools as they were, to the next reaping.
pub async fn reap_now(daemon: &Arc<Daemon>, templates: &[String]) {
    let removed = async {
        let mut tx = daemon.store.begin().await?;
        let removed = reap(daemon, &mut tx, templates).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(removed)
    }
    .await;
    if let Ok(removed) = removed {
        gone(daemon, removed).await;
    }
}

/// At the daemon's start: every tool no agent has is removed. A
/// connect scope is counted only while the daemon runs, so a tool that
/// one alone was keeping when the daemon last stopped is kept by
/// nothing now.
pub async fn sweep(daemon: &Arc<Daemon>) -> Result<(), store::Error> {
    let templates = {
        let mut conn = daemon.store.acquire().await?;
        tools::unheld_templates(&mut conn).await?
    };
    if templates.is_empty() {
        return Ok(());
    }
    reap_now(daemon, &templates).await;
    Ok(())
}
