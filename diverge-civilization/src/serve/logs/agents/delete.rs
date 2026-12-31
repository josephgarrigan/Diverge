//! Deleting agents' logs, from the oldest entry on.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::reference;
use diverge_sdk::civilization::endpoints::logs::agents::delete::client::request;
use diverge_sdk::civilization::endpoints::logs::agents::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::stream::{self, StreamExt as _, TryStreamExt as _};
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::logs::{self, Deleted, Limits};
use crate::serve::logs::{AT_ONCE, Failure};
use crate::serve::reply;
use crate::store::{self, AgentId, agents};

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

/// Delete the oldest entries of the agents' logs. The rules:
///
/// 1. The error where no agent is named; one named twice is one.
/// 2. **Every one is there, or nothing goes**: `NotFound` names each that
///    is none.
/// 3. **What waits in the logs is written first**, before the
///    transaction begins, so that none of it is deleted and then written
///    again: see [`logs::delete`]. The error where it will not be, and
///    nothing goes.
/// 4. **One transaction**, on the records' own connection, whose commit
///    waits for the disk: once answered, what went is gone, and the
///    numbers that went are kept, whatever ends the civilization or its
///    database's host. The agents are found again in it, since rule 3
///    let time pass.
/// 5. **What was kept from `before` on stays**, the request's own entry
///    among it, where an agent deletes its own log; and so does a block that
///    is not whole, which is counted as skipped: see [`logs::delete`].
/// 6. **An agent deleted meanwhile** takes its log with it, and is no
///    failure.
///
/// Nobody watching a log is told: a watch sends what is appended.
async fn serve(frame: request::Frame, before: DateTime<Utc>, civilization: &Civilization) -> Result<Frame, Failure> {
    // Rule 1.
    if frame.agents.is_empty() {
        return Ok(Frame::Error(reply::failure(&"no agent is named")));
    }
    let mut named: Vec<reference::Agent> = Vec::with_capacity(frame.agents.len());
    for agent in frame.agents {
        if !named.contains(&agent) {
            named.push(agent);
        }
    }
    // Rule 2.
    let found = {
        let mut conn = civilization.store.acquire().await?;
        find(&mut conn, &named).await?
    };
    let books = match found {
        Ok(books) => books,
        Err(agents) => return Ok(Frame::NotFound { agents }),
    };
    // Rule 3.
    stream::iter(books).map(|agent| flush(civilization, agent)).buffer_unordered(AT_ONCE).try_collect::<()>().await?;
    // Rule 4.
    let mut tx = civilization.store.begin().await?;
    let books = match find(&mut tx, &named).await? {
        Ok(books) => books,
        Err(agents) => return Ok(Frame::NotFound { agents }),
    };
    let limits = Limits { logs_index_to: frame.logs_index_to, created_to: frame.created_to, before };
    let Deleted { count, skipped } = logs::delete(&mut tx, &books, limits).await?;
    tx.commit().await.map_err(store::Error::from)?;
    Ok(Frame::Deleted { count, skipped })
}

/// Rule 2: the agents `named`, or those of them that are none.
async fn find(conn: &mut PgConnection, named: &[reference::Agent]) -> Result<Result<Vec<AgentId>, Vec<reference::Agent>>, store::Error> {
    let mut books = Vec::with_capacity(named.len());
    let mut none = Vec::new();
    for agent in named {
        match agents::by_reference(conn, agent, false).await? {
            Some(agent) => books.push(agent.id),
            None => none.push(agent.clone()),
        }
    }
    Ok(if none.is_empty() { Ok(books) } else { Err(none) })
}

/// Rule 3, of one agent's log.
async fn flush(civilization: &Civilization, agent: AgentId) -> Result<(), logs::Error> {
    civilization.live.log(&civilization.logs, &civilization.store, agent).await.flush(&civilization.logs).await
}
