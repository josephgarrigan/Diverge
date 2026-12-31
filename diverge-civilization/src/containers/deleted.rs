//! A tool deleted: its records, and what is live of it.

use std::sync::Arc;

use sqlx::PgConnection;

use super::{ToolKey, eager, tool_log};
use crate::civilization::{Civilization, Kind};
use crate::database;
use crate::store::agents::Agent;
use crate::store::tools::Tool;
use crate::store::{self, tools};

/// Remove the tool, in the caller's transaction. The caller commits,
/// and then tells [`gone`]. The rules:
///
/// 1. **Three things remove one, and nothing else does**: its own
///    delete, an agent's that owns it or that alone has it where it goes
///    with its template (see [`going`](crate::authorizers::going)), and the undoing of a failed attach
///    that made it. A tool nothing has is kept. None goes
///    while an account or a template names it its authorizer, which its
///    delete and its agent's see to.
/// 2. **Under the template's lock** — [`lock`](tools::lock) — which is
///    the caller's to hold. What makes a tool and what gives an agent
///    one take the same lock, so a tool the caller found nothing had is
///    had by nothing when it goes.
/// 3. **Its own compartment goes with it.** A tool an agent owns has an
///    `instance` compartment of the database, which is taken off record
///    in this transaction and dropped once it commits. `owner` is that
///    agent; `None` for a tool that is nobody's in particular, which
///    has none.
/// 4. **The template stays**, and its compartment and its image's.
pub async fn remove(civilization: &Civilization, conn: &mut PgConnection, tool: &Tool, owner: Option<&Agent>) -> Result<(), store::Error> {
    // Rule 3.
    if let Some(instance) = database::instance_of_tool(tool, owner) {
        database::remove(civilization, conn, &instance).await?;
    }
    tools::delete(conn, tool.id).await
}

/// What follows a [`remove`] whose transaction committed, `removed`
/// being the tools it took: the compartments taken off record are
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
    crate::exposures::sync(civilization, Some(&removed)).await;
    civilization.live.changed(Kind::Tools);
    civilization.live.changed(Kind::PostgresCompartments);
}
