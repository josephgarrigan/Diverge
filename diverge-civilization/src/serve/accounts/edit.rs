//! Editing an account: a patch to its description and its authorizer.

use diverge_sdk::civilization::endpoints::accounts::edit::client::request::{self, Editable};
use diverge_sdk::civilization::endpoints::accounts::edit::server::response::Frame;
use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use crate::authorizers::{self, Refused};
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::inner;
use crate::serve::reply;
use crate::store::tools::named::Namer;
use crate::store::{self, AccountId, accounts};

use super::closing;

/// Answer the edit and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let (answer, closing) = match serve(frame, &who, civilization).await {
        Ok(answer) => answer,
        Err(error) => (Frame::Error(reply::failure(&error)), None),
    };
    closing::answer(&scope, &answer, closing, &who, civilization).await;
}

/// `NotFound`; the `patch` error for a patch that could not be applied
/// or a result that is not an account's editable members;
/// `AuthorizerNotFound`, or the error, for an authorizer the edit
/// changes to one that may not be named: see [`fit`](authorizers::fit)
/// and [`name`](authorizers::name); else the account as the result
/// states, whole or not at all. The authorizer is found to fit before
/// the account is held, so an account edited meanwhile is read again and
/// patched as it then stands. The identity is not editable — an account is its
/// identity — and every connection a client holds as the account is
/// closed by an edit, so it connects again as the account now stands:
/// see [`closing::answer`], which the account is handed back for.
/// An administrator is edited as any account is: the authorizer it is
/// given is asked nothing while it is one, and is its own once it is an
/// administrator no more.
async fn serve(frame: request::Frame, who: &Who, civilization: &Arc<Civilization>) -> Result<(Frame, Option<AccountId>), store::Error> {
    let mut fitting: Option<Authorizer> = None;
    loop {
        let mut tx = civilization.store.begin().await?;
        let Some(creator) = who.creator(&mut tx).await? else {
            return Ok((Frame::Unauthorized, None));
        };
        let Some(account) = accounts::by_identity(&mut tx, &frame.account, true).await? else {
            return Ok((Frame::NotFound, None));
        };
        let current = Editable {
            description: account.description.clone(),
            authorizer: account.authorizer.clone(),
        };
        let result = match inner::patched(&current, &frame.patch) {
            Ok(result) => result,
            Err(what) => return Ok((Frame::Error(reply::patch(&what)), None)),
        };
        // One named already is held, and is what it was.
        if result.authorizer != current.authorizer && fitting.as_ref() != Some(&result.authorizer) {
            drop(tx);
            if let Err(refused) = authorizers::fit(civilization, &result.authorizer).await? {
                return Ok((refusal(refused), None));
            }
            fitting = Some(result.authorizer);
            continue;
        }
        let named = match authorizers::name(&mut tx, Namer::Account(account.id), &result.authorizer, &creator).await? {
            Ok(named) => named,
            Err(refused) => return Ok((refusal(refused), None)),
        };
        accounts::update(&mut tx, account.id, &accounts::Columns { description: result.description, authorizer: result.authorizer }).await?;
        tx.commit().await?;
        authorizers::settle(civilization, &named).await;
        civilization.live.changed(Kind::Accounts);
        return Ok((Frame::Edited, Some(account.id)));
    }
}

/// An authorizer that may not be named, as the answer.
fn refusal(refused: Refused) -> Frame {
    match refused {
        Refused::NotFound => Frame::AuthorizerNotFound,
        Refused::Error(why) => Frame::Error(reply::failure(&why)),
    }
}
