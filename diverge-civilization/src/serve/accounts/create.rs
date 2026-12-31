//! Creating an account.

use diverge_sdk::civilization::endpoints::accounts::create::client::request;
use diverge_sdk::civilization::endpoints::accounts::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use std::sync::Arc;

use crate::authorizers::{self, Refused};
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::reply;
use crate::store::tools::named::Namer;
use crate::store::{self, accounts};

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `AuthorizerNotFound`, or the error, for an authorizer that may not be
/// named: see [`fit`](authorizers::fit) and [`name`](authorizers::name);
/// `Exists` for an identity another account is; else the account made,
/// its authorizer the one named from the first. From the commit on, a
/// client whose token establishes the identity is admitted at the
/// handshake as the account.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    if let Err(refused) = authorizers::fit(civilization, &frame.authorizer).await? {
        return Ok(refusal(refused));
    }
    let mut tx = civilization.store.begin().await?;
    let Some(creator) = who.creator(&mut tx).await? else {
        return Ok(Frame::Unauthorized);
    };
    let new = accounts::New {
        identity: frame.identity,
        description: frame.description,
        authorizer: frame.authorizer,
        creator,
    };
    let id = match accounts::create(&mut tx, &new).await? {
        accounts::Created::Created(id) => id,
        accounts::Created::Exists => return Ok(Frame::Exists),
    };
    let named = match authorizers::name(&mut tx, Namer::Account(id), &new.authorizer, &new.creator).await? {
        Ok(named) => named,
        Err(refused) => return Ok(refusal(refused)),
    };
    tx.commit().await?;
    authorizers::settle(civilization, &named).await;
    civilization.live.changed(Kind::Accounts);
    Ok(Frame::Created)
}

/// An authorizer that may not be named, as the answer.
fn refusal(refused: Refused) -> Frame {
    match refused {
        Refused::NotFound => Frame::AuthorizerNotFound,
        Refused::Error(why) => Frame::Error(reply::failure(&why)),
    }
}
