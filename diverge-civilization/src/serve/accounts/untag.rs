//! Untagging an account.

use diverge_sdk::civilization::endpoints::accounts::untag::client::request;
use diverge_sdk::civilization::endpoints::accounts::untag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, accounts, tags};

/// Answer the untag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags off the account, a tag not held nothing to
/// take, and an empty list changing nothing.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(account) = accounts::by_identity(&mut tx, &frame.account, true).await? else {
        return Ok(Frame::NotFound);
    };
    accounts::set_tags(&mut tx, account.id, &tags::without(&account.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::Accounts);
    Ok(Frame::Untagged)
}
