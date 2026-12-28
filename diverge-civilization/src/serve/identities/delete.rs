//! Deleting one of the civilization's identities.

use diverge_sdk::civilization::endpoints::identities::delete::client::request;
use diverge_sdk::civilization::endpoints::identities::delete::server::response::Frame;
use diverge_sdk::civilization::endpoints::identities::list::server::response::Source;
use diverge_sdk::civilization::grant::identities::Over;
use diverge_sdk::identities::Name;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::held;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, identities, in_use};

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `delete` grant at all; `Error` for files that could
/// not be read; `NotFound` for an identity the civilization neither has nor
/// is missing; `Forbidden` for one the grants do not reach; `Own` for the one
/// the civilization is, wherever it is kept; `Filesystem` for one that is a
/// file alone; `InUse` for one a record of a remote civilization names, there
/// or missing; else the identity and its tags gone in one transaction — its
/// tags staying only where a file of it does.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let name = Name { issuer: frame.identity.issuer.clone(), subject: frame.identity.subject.clone() };
    let _turn = civilization.authenticator.kept().hold(&name).await;
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::identities::holds(&standing, Over::Delete) {
        return Ok(Frame::Forbidden);
    }
    identities::lock(&mut tx, &frame.identity).await?;
    let found = match held(&mut tx, civilization).await? {
        Ok(identities) => identities
            .into_iter()
            .find(|identity| identity.issuer == name.issuer && identity.subject == name.subject),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    let Some(identity) = found else {
        return Ok(Frame::NotFound);
    };
    if !judge::identities::over(&standing, Over::Delete, &identity) {
        return Ok(Frame::Forbidden);
    }
    if civilization.authenticator.own() == Some(&frame.identity) {
        return Ok(Frame::Own);
    }
    if identity.source == Source::Filesystem {
        return Ok(Frame::Filesystem);
    }
    if in_use::identity(&mut tx, &frame.identity).await? {
        return Ok(Frame::InUse);
    }
    let filed = match civilization.authenticator.files() {
        Some(files) => match files.list().await {
            Ok(names) => names.contains(&name),
            Err(error) => return Ok(Frame::Error(reply::failure(&error))),
        },
        None => false,
    };
    identities::delete(&mut tx, &name, !filed).await?;
    tx.commit().await?;
    Ok(Frame::Deleted)
}
