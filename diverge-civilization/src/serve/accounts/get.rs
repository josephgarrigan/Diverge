//! Getting one account.

use diverge_sdk::civilization::endpoints::accounts::get::client::request;
use diverge_sdk::civilization::endpoints::accounts::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store::{self, accounts};

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound` for a reference naming no account; else the account as a
/// list reports it.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(account) = accounts::by_identity(&mut conn, &frame.account, false).await? else {
        return Ok(Frame::NotFound);
    };
    let connected = civilization.live.is_connected(account.id).await;
    Ok(Frame::Found(account.report(connected)))
}
