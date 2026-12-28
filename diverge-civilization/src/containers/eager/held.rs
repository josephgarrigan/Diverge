//! An eager tool's attachments, read anew.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;
use sqlx::PgConnection;

use super::{keep, unkeep};
use crate::containers::ToolKey;
use crate::civilization::Civilization;
use crate::store::{self, tools};

/// What may hold the tool as an eager tool changed: whether any agent
/// is attached to it is read anew from the records, and the tool kept
/// or kept no more by it. The rules:
///
/// 1. **Eager, and had.** A tool whose image's mode is
///    `eager`, that any agent has: declared by its latest
///    registration, or listed on its record. Its [`Holds`](crate::containers::Holds) say
///    so — rule 7 of [`idle_tool`](crate::containers::idle_tool) — and
///    it is kept: its supervisor started if it had none, its first
///    start deployed by `cause`.
/// 2. **Anything else** — a lazy tool, an eager tool no agent has, a
///    tool whose row is gone — is not
///    held by attachment and is kept no more: its supervisor is
///    stilled, and its run, if one is up, is left to its idle clock,
///    which counts from here.
/// 3. **A store that cannot be read says nothing.** The tool is left
///    as it was, rather than an eager tool let go for want of an
///    answer.
pub async fn held(civilization: &Arc<Civilization>, key: ToolKey, cause: Cause) {
    let attached = match civilization.store.acquire().await {
        Ok(mut conn) => attached(&mut conn, key).await,
        Err(error) => Err(error),
    };
    // Rule 3.
    let Ok(attached) = attached else {
        return;
    };
    civilization.live.holds(key).await.attached.send_replace(attached);
    if attached {
        // Rule 1.
        keep(civilization, key, cause).await;
    } else {
        // Rule 2.
        unkeep(civilization, key).await;
        civilization.live.release_holds(key).await;
    }
}

/// Whether the tool is an eager tool an agent has, declared or
/// listed, from the records.
async fn attached(conn: &mut PgConnection, key: ToolKey) -> Result<bool, store::Error> {
    let Some(tool) = tools::by_id(conn, key, false).await? else {
        return Ok(false);
    };
    if !tool.is_eager() {
        return Ok(false);
    }
    tools::holds::held(conn, key).await
}
