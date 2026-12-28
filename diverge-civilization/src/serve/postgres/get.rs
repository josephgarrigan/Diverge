//! Which database the civilization serves.

use diverge_sdk::civilization::endpoints::postgres::get::client::request;
use diverge_sdk::civilization::endpoints::postgres::get::server::response::Frame;
use diverge_sdk::civilization::grant::postgres::Action;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` without the `get` grant; else the mode — local, or the
/// remote URL with its password taken out.
async fn serve(_: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::postgres::holds(&standing, Action::Get) {
        return Ok(Frame::Forbidden);
    }
    Ok(Frame::Mode(civilization.database.reported()))
}
