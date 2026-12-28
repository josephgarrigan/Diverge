//! Getting one account.

use diverge_sdk::civilization::endpoints::accounts::get::client::request;
use diverge_sdk::civilization::endpoints::accounts::get::server::response::Frame;
use diverge_sdk::civilization::grant::accounts::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, accounts};

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all, before anything is looked
/// at; `NotFound` for a
/// reference naming no account; `Forbidden` for
/// one the grants do not reach; else the account as a list reports
/// it.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::accounts::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    let Some(account) = accounts::by_identity(&mut conn, &frame.account, false).await? else {
        return Ok(Frame::NotFound);
    };
    let connected = civilization.live.is_connected(account.id).await;
    if !judge::accounts::over(&standing, Over::Get, &account, connected) {
        return Ok(Frame::Forbidden);
    }
    Ok(Frame::Found(account.report(connected)))
}
