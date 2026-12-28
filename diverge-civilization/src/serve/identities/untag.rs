//! Untagging one of the civilization's identities.

use diverge_sdk::civilization::endpoints::identities::untag::client::request;
use diverge_sdk::civilization::endpoints::identities::untag::server::response::Frame;
use diverge_sdk::civilization::grant::Tagging;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::held;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, identities, tags};

/// Answer the untag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `untag` grant at all; `NotFound` for an identity
/// the civilization does not have; `Error` for files that could not be read;
/// `Forbidden` for an identity the grants do not reach, or a tag the
/// grant does not cover; else the tags off the identity — the civilization's,
/// kept by its issuer and subject — a tag it does not hold no failure, and an
/// empty list changing nothing.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::identities::holds_tagging(&standing, Tagging::Untag) {
        return Ok(Frame::Forbidden);
    }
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
    if !judge::identities::tagging(&standing, Tagging::Untag, &identity, &frame.tags) {
        return Ok(Frame::Forbidden);
    }
    identities::set_tags(&mut tx, &frame.identity, &tags::without(&identity.tags, &frame.tags)).await?;
    tx.commit().await?;
    Ok(Frame::Untagged)
}
