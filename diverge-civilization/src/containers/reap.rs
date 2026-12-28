//! A tool nothing has any more, removed.

use std::sync::Arc;

use sqlx::PgConnection;

use super::{ToolKey, eager, tool_log};
use crate::civilization::{Civilization, Kind};
use crate::database;
use crate::store::{self, agents, tools};

/// Remove, in the caller's transaction, every tool of `templates` that
/// nothing has, and answer which went: what every change to who has a
/// tool is followed by. The caller commits, and then tells [`gone`].
/// The rules:
///
/// 1. **A tool is had two ways.** An agent's last registration
///    declared it, or an agent's record lists it — each a hold of that
///    agent's on record. A tool had neither way is removed, of either
///    scope. No request removes one, and nothing else does but its
///    owning agent's delete.
/// 2. **Under the template's lock.** Every template is locked first,
///    in the one order — [`lock_all`](tools::lock_all) — and each
///    tool's holds are read under it. What makes a tool and what gives
///    an agent one take the same lock before they count themselves in,
///    so a tool is either had before it is looked at here, or gone
///    before anything can come to have it.
/// 3. **Its own compartment goes with it.** A tool an agent owns has
///    an `instance` compartment of the database, which is taken off
///    record in this transaction and dropped once it commits. A
///    template's compartment is the template's, and stays.
/// 4. **The template stays.** Removing a template's last tool removes
///    nothing of the template: only its own delete does.
pub async fn reap(civilization: &Civilization, conn: &mut PgConnection, templates: &[String]) -> Result<Vec<ToolKey>, store::Error> {
    // Rule 2.
    tools::lock_all(conn, templates).await?;
    let mut sorted: Vec<&String> = templates.iter().collect();
    sorted.sort();
    sorted.dedup();
    let mut removed = Vec::new();
    for template in sorted {
        for tool in tools::of_template(conn, template, true).await? {
            // Rule 1.
            if tools::holds::held(conn, tool.id).await? {
                continue;
            }
            // Rule 3.
            let owner = match tool.owner_agent {
                Some(owner) => agents::by_id(conn, owner, false).await?,
                None => None,
            };
            if let Some(instance) = database::instance_of_tool(&tool, owner.as_ref()) {
                database::remove(civilization, conn, &instance).await?;
            }
            tools::delete(conn, tool.id).await?;
            removed.push(tool.id);
        }
    }
    Ok(removed)
}

/// What follows a [`reap`] whose transaction committed, `removed`
/// being what it took: the compartments it took off record are
/// dropped; each tool is retired — its keeping ended where it was an
/// eager tool kept, and its run, if one is up, stopped, since its row
/// is gone — and its log forgotten; and what the tools exposed is
/// wanted no more. With none removed, nothing is done.
pub async fn gone(civilization: &Arc<Civilization>, removed: Vec<ToolKey>) {
    if removed.is_empty() {
        return;
    }
    // A drop that fails stays to be dropped, and the next one, or the
    // next start, finishes it.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    for key in &removed {
        eager::retire(civilization, *key).await;
        tool_log::forget(civilization, *key).await;
    }
    crate::exposures::sync(civilization).await;
    civilization.live.changed(Kind::Tools);
    civilization.live.changed(Kind::PostgresCompartments);
}

/// [`reap`] in a transaction of its own, and [`gone`] after it. A store
/// that cannot be written leaves the tools as they were, to the next
/// reaping.
async fn reap_now(civilization: &Arc<Civilization>, templates: &[String]) {
    let removed = async {
        let mut tx = civilization.store.begin().await?;
        let removed = reap(civilization, &mut tx, templates).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(removed)
    }
    .await;
    if let Ok(removed) = removed {
        gone(civilization, removed).await;
    }
}

/// At the civilization's start: every tool no agent has is removed.
pub async fn sweep(civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let templates = {
        let mut conn = civilization.store.acquire().await?;
        tools::unheld_templates(&mut conn).await?
    };
    if templates.is_empty() {
        return Ok(());
    }
    reap_now(civilization, &templates).await;
    Ok(())
}
