//! Which database the civilization serves.

use diverge_sdk::civilization::endpoints::postgres::get::client::request;
use diverge_sdk::civilization::endpoints::postgres::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The mode — local, or the remote URL with its password taken out.
async fn serve(_: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    Ok(Frame::Mode(civilization.database.reported()))
}
