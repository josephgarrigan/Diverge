//! Tagging an account.

use diverge_sdk::civilization::endpoints::accounts::tag::client::request;
use diverge_sdk::civilization::endpoints::accounts::tag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, accounts, tags};

/// Answer the tag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags on the account, a tag held already held
/// still, and an empty list changing nothing.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(account) = accounts::by_identity(&mut tx, &frame.account, true).await? else {
        return Ok(Frame::NotFound);
    };
    accounts::set_tags(&mut tx, account.id, &tags::with(&account.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::Accounts);
    Ok(Frame::Tagged)
}
