//! Deleting accounts' logs, from the oldest entry on.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::endpoints::accounts::Reference;
use diverge_sdk::civilization::endpoints::logs::accounts::delete::client::request;
use diverge_sdk::civilization::endpoints::logs::accounts::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::stream::{self, StreamExt as _, TryStreamExt as _};
use sqlx::PgConnection;

use crate::civilization::Civilization;
use crate::logs::{self, Deleted, Limits};
use crate::serve::logs::{AT_ONCE, Failure};
use crate::serve::reply;
use crate::store::{self, AccountId, accounts};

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

/// Delete the oldest entries of the accounts' logs. The rules:
///
/// 1. The error where no account is named; one named twice is one.
/// 2. **Every one is there, or nothing goes**: `NotFound` names each that
///    is none.
/// 3. **What waits in the logs is written first**, before the
///    transaction begins, so that none of it is deleted and then written
///    again: see [`logs::delete`]. The error where it will not be, and
///    nothing goes.
/// 4. **One transaction**, on the records' own connection, whose commit
///    waits for the disk: once answered, what went is gone, and the
///    numbers that went are kept, whatever ends the civilization or its
///    database's host. The accounts are found again in it, since rule 3
///    let time pass.
/// 5. **What was kept from `before` on stays**, the request's own entry
///    among it: see [`logs::delete`].
/// 6. **An account deleted meanwhile** takes its log with it, and is no
///    failure.
///
/// Nobody watching a log is told: a watch sends what is appended.
async fn serve(frame: request::Frame, before: DateTime<Utc>, civilization: &Civilization) -> Result<Frame, Failure> {
    // Rule 1.
    if frame.accounts.is_empty() {
        return Ok(Frame::Error(reply::failure(&"no account is named")));
    }
    let mut named: Vec<Reference> = Vec::with_capacity(frame.accounts.len());
    for account in frame.accounts {
        if !named.contains(&account) {
            named.push(account);
        }
    }
    // Rule 2.
    let found = {
        let mut conn = civilization.store.acquire().await?;
        find(&mut conn, &named).await?
    };
    let books = match found {
        Ok(books) => books,
        Err(accounts) => return Ok(Frame::NotFound { accounts }),
    };
    // Rule 3.
    stream::iter(books).map(|account| flush(civilization, account)).buffer_unordered(AT_ONCE).try_collect::<()>().await?;
    // Rule 4.
    let mut tx = civilization.store.begin().await?;
    let books = match find(&mut tx, &named).await? {
        Ok(books) => books,
        Err(accounts) => return Ok(Frame::NotFound { accounts }),
    };
    let limits = Limits { logs_index_to: frame.logs_index_to, created_to: frame.created_to, before };
    let Deleted { count, skipped } = logs::delete(&mut tx, &books, limits).await?;
    tx.commit().await.map_err(store::Error::from)?;
    Ok(Frame::Deleted { count, skipped })
}

/// Rule 2: the accounts `named`, or those of them that are none.
async fn find(conn: &mut PgConnection, named: &[Reference]) -> Result<Result<Vec<AccountId>, Vec<Reference>>, store::Error> {
    let mut books = Vec::with_capacity(named.len());
    let mut none = Vec::new();
    for account in named {
        match accounts::by_identity(conn, account, false).await? {
            Some(account) => books.push(account.id),
            None => none.push(account.clone()),
        }
    }
    Ok(if none.is_empty() { Ok(books) } else { Err(none) })
}

/// Rule 3, of one account's log, let go after, as rule 2 of
/// [`command_log`](crate::civilization::Live::command_log) states.
async fn flush(civilization: &Civilization, account: AccountId) -> Result<(), logs::Error> {
    let log = civilization.live.command_log(account).await;
    let written = log.flush(&civilization.logs).await;
    drop(log);
    civilization.live.release_command_log(account).await;
    written
}
