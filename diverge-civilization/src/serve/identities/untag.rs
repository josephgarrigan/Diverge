//! Untagging one of the civilization's identities.

use diverge_sdk::civilization::endpoints::identities::untag::client::request;
use diverge_sdk::civilization::endpoints::identities::untag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::held;
use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store::{self, identities, tags};

/// Answer the untag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound` for an identity the civilization does not have; `Error` for
/// files that could not be read; else the tags off the identity — the
/// civilization's, kept by its issuer and subject — a tag it does not
/// hold no failure, and an empty list changing nothing.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    identities::lock(&mut tx, &frame.identity).await?;
    let found = match held(&mut tx, civilization).await? {
        Ok(identities) => identities
            .into_iter()
            .find(|identity| identity.issuer == frame.identity.issuer && identity.subject == frame.identity.subject),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    let Some(identity) = found else {
        return Ok(Frame::NotFound);
    };
    identities::set_tags(&mut tx, &frame.identity, &tags::without(&identity.tags, &frame.tags)).await?;
    tx.commit().await?;
    Ok(Frame::Untagged)
}
