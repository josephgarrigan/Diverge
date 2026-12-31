//! Creating a tool template.

use std::sync::Arc;

use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::endpoints::tools::templates::create::client::request;
use diverge_sdk::civilization::endpoints::tools::templates::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::authorizers::{self, Refused};
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::reply;
use crate::store::{self, tools, tools_templates};
use crate::store::hash;
use crate::store::tools::named::Namer;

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
/// named: see [`fit`](authorizers::fit) and [`name`](authorizers::name),
/// which make its tool where there is none; else the template's id —
/// the hash of its own compact JSON — with `Created` when the civilization
/// made it, or made it again after a delete, and `Exists` when it was
/// there, the same id either way.
///
/// What the template exposes is checked before it is made: a list of
/// exposures as [`check`](crate::exposures::check) holds one — a path
/// that is one, a provider on record, no two alike. From its create
/// until its delete the template holds every provider its exposures
/// name: see [`in_use`](store::providers::in_use).
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    if let Err(refused) = authorizers::fit(civilization, &frame.template.authorizer).await? {
        return Ok(refusal(refused));
    }
    let mut tx = civilization.store.begin().await?;
    let Some(creator) = who.creator(&mut tx).await? else {
        return Ok(Frame::Unauthorized);
    };
    // Its own lock, which its delete takes, and its authorizer's, in the
    // one order, before any row.
    let id = hash::template_id(&frame.template.hashed()).map_err(store::Error::Json)?;
    let mut locked = vec![id.clone()];
    match &frame.template.authorizer {
        Authorizer::Admin(_) | Authorizer::None(_) => {}
        Authorizer::Instance(named) => locked.push(named.template.clone()),
        Authorizer::Template(named) => locked.push(named.template.clone()),
    }
    tools::lock_all(&mut tx, &locked).await?;
    if let Some(why) = crate::exposures::check(&mut tx, &frame.template.expose).await? {
        return Ok(Frame::Error(reply::failure(&why)));
    }
    let new = tools_templates::New {
        id: id.clone(),
        template: frame.template,
        creator,
    };
    let made = tools_templates::create(&mut tx, &new).await?;
    let named = match authorizers::name(&mut tx, Namer::ToolTemplate(&id), &new.template.authorizer, &new.creator).await? {
        Ok(named) => named,
        Err(refused) => return Ok(refusal(refused)),
    };
    tx.commit().await?;
    authorizers::settle(civilization, &named).await;
    civilization.live.changed(Kind::ToolsTemplates);
    Ok(match made {
        tools_templates::Created::Created => Frame::Created(id),
        tools_templates::Created::Exists => Frame::Exists(id),
    })
}

/// An authorizer that may not be named, as the answer.
fn refusal(refused: Refused) -> Frame {
    match refused {
        Refused::NotFound => Frame::AuthorizerNotFound,
        Refused::Error(why) => Frame::Error(reply::failure(&why)),
    }
}
