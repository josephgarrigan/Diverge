//! Getting one of the civilization's identities, with its tags.

use diverge_sdk::civilization::endpoints::identities::get::client::request;
use diverge_sdk::civilization::endpoints::identities::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::held;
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

/// `Error` for files that could not be read; `NotFound` for an identity
/// the civilization does not have; else the identity as a list reports
/// it, with its tags.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let found = match held(&mut conn, civilization).await? {
        Ok(identities) => identities
            .into_iter()
            .find(|identity| identity.issuer == frame.identity.issuer && identity.subject == frame.identity.subject),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    let Some(identity) = found else {
        return Ok(Frame::NotFound);
    };
    Ok(Frame::Found(identity))
}
