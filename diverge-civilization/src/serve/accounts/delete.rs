//! Deleting an account.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::accounts::delete::client::request;
use diverge_sdk::civilization::endpoints::accounts::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::authorizers;
use crate::logs;
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::reply;
use crate::store::tools::named::{self, Namer};
use crate::store::{self, AccountId, accounts};

use super::closing;

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let (answer, closing) = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => (Frame::Error(reply::failure(&error)), None),
    };
    closing::answer(&scope, &answer, closing, &who, civilization).await;
}

/// `NotFound`; `Administrator` for one that is an administrator, which
/// the next start would only make again; else the account gone, the tool
/// it named its authorizer let go, what it created keeping its creator,
/// and the account, whose connections are to be closed: see
/// [`closing::answer`].
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(Frame, Option<AccountId>), store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(account) = accounts::by_identity(&mut tx, &frame.account, true).await? else {
        return Ok((Frame::NotFound, None));
    };
    if account.admin {
        return Ok((Frame::Administrator, None));
    }
    // What it named its authorizer is let go with it.
    let named = named::set(&mut tx, Namer::Account(account.id), None).await?;
    accounts::delete(&mut tx, account.id).await?;
    tx.commit().await?;
    authorizers::settle(civilization, &named).await;
    // Its command log goes with it, what waits to be written there
    // first; a log that cannot be removed is left where it lies, the
    // account gone either way.
    civilization.live.end_command_log(&civilization.logs, account.id).await;
    let _ = logs::remove(&civilization.store, account.id).await;
    civilization.live.changed(Kind::Accounts);
    Ok((Frame::Deleted, Some(account.id)))
}
