//! Deleting tools' logs, from the oldest entry on.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::reference;
use diverge_sdk::civilization::endpoints::logs::tools::delete::client::request;
use diverge_sdk::civilization::endpoints::logs::tools::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::stream::{self, StreamExt as _, TryStreamExt as _};
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::logs::{self, Deleted, Limits};
use crate::serve::logs::{AT_ONCE, Failure};
use crate::serve::reply;
use crate::store::{self, ToolId, tools};

/// Answer the delete and finish the scope. `before` is when the request
/// was let through, taken before it was logged.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, before: DateTime<Utc>, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, before, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// Delete the oldest entries of the tools' logs. The rules:
///
/// 1. The error where no tool is named; one named twice is one.
/// 2. **Every one is there, or nothing goes**: `NotFound` names each that
///    is none.
/// 3. **What waits in the logs is written first**, before the
///    transaction begins, so that none of it is deleted and then written
///    again: see [`logs::delete`]. The error where it will not be, and
///    nothing goes.
/// 4. **One transaction**, on the records' own connection, whose commit
///    waits for the disk: once answered, what went is gone, and the
///    numbers that went are kept, whatever ends the civilization or its
///    database's host. The tools are found again in it, since rule 3
///    let time pass.
/// 5. **What was kept from `before` on stays**, the request's own entry
///    among it, where a tool deletes its own log; and so does what is not
///    finished, which is counted as skipped: see [`logs::delete`].
/// 6. **A tool deleted meanwhile** takes its log with it, and is no
///    failure.
///
/// Nobody watching a log is told: a watch sends what is appended.
async fn serve(frame: request::Frame, before: DateTime<Utc>, civilization: &Civilization) -> Result<Frame, Failure> {
    // Rule 1.
    if frame.tools.is_empty() {
        return Ok(Frame::Error(reply::failure(&"no tool is named")));
    }
    let mut named: Vec<reference::Tool> = Vec::with_capacity(frame.tools.len());
    for tool in frame.tools {
        if !named.contains(&tool) {
            named.push(tool);
        }
    }
    // Rule 2.
    let found = {
        let mut conn = civilization.store.acquire().await?;
        find(&mut conn, &named).await?
    };
    let books = match found {
        Ok(books) => books,
        Err(tools) => return Ok(Frame::NotFound { tools }),
    };
    // Rule 3.
    stream::iter(books).map(|tool| flush(civilization, tool)).buffer_unordered(AT_ONCE).try_collect::<()>().await?;
    // Rule 4.
    let mut tx = civilization.store.begin().await?;
    let books = match find(&mut tx, &named).await? {
        Ok(books) => books,
        Err(tools) => return Ok(Frame::NotFound { tools }),
    };
    let limits = Limits { logs_index_to: frame.logs_index_to, created_to: frame.created_to, before };
    let Deleted { count, skipped } = logs::delete(&mut tx, &books, limits).await?;
    tx.commit().await.map_err(store::Error::from)?;
    Ok(Frame::Deleted { count, skipped })
}

/// Rule 2: the tools `named`, or those of them that are none.
async fn find(conn: &mut PgConnection, named: &[reference::Tool]) -> Result<Result<Vec<ToolId>, Vec<reference::Tool>>, store::Error> {
    let mut books = Vec::with_capacity(named.len());
    let mut none = Vec::new();
    for tool in named {
        match tools::by_reference(conn, tool, false).await? {
            Some(tool) => books.push(tool.id),
            None => none.push(tool.clone()),
        }
    }
    Ok(if none.is_empty() { Ok(books) } else { Err(none) })
}

/// Rule 3, of one tool's log.
async fn flush(civilization: &Civilization, tool: ToolId) -> Result<(), logs::Error> {
    civilization.live.tool_log(&civilization.logs, &civilization.store, tool).await.flush(&civilization.logs).await
}
