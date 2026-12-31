//! Creating a agent template.

use std::sync::Arc;

use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::endpoints::agents::templates::create::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::authorizers::{self, Refused};
use crate::civilization::{Civilization, Kind};
use crate::judge::Who;
use crate::serve::reply;
use crate::store::{self, agents_templates, tools, tools_templates};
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

/// Make the template, or find it made. The rules, in order:
///
/// 1. **No tool template is listed twice**, or it is the error.
/// 2. **Its authorizer may be named**: `AuthorizerNotFound`, or the
///    error, for one that may not. See [`fit`](authorizers::fit) and
///    [`name`](authorizers::name), which make its tool where there is
///    none.
/// 3. **Every tool template it lists is there**, or the answer is
///    `ToolTemplateNotFound`, naming each that is not. Nothing else is
///    asked of one here: whether a tool may be made from it is asked where
///    one is, as an agent is created. It is asked under the lock of each,
///    which the delete of one takes too, all taken in one order with the
///    authorizer's.
/// 4. **One transaction**: the template, what it lists and what it names.
///    The answer is its id — the hash of its own compact JSON — with
///    `Created` when the civilization made it, or made it again after a
///    delete, and `Exists` when it was there, the same id either way.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let listed = &frame.template.tools;
    if let Some(twice) = listed.iter().enumerate().find_map(|(index, id)| listed[..index].contains(id).then_some(id)) {
        return Ok(Frame::Error(reply::failure(&format!("the tool template {twice} is listed twice"))));
    }
    // Rule 2.
    if let Err(refused) = authorizers::fit(civilization, &frame.template.authorizer).await? {
        return Ok(refusal(refused));
    }
    let mut tx = civilization.store.begin().await?;
    let Some(creator) = who.creator(&mut tx).await? else {
        return Ok(Frame::Unauthorized);
    };
    // Rule 3.
    let mut locked = listed.clone();
    match &frame.template.authorizer {
        Authorizer::Admin(_) | Authorizer::None(_) => {}
        Authorizer::Instance(named) => locked.push(named.template.clone()),
        Authorizer::Template(named) => locked.push(named.template.clone()),
    }
    tools::lock_all(&mut tx, &locked).await?;
    let mut missing = Vec::new();
    for id in listed {
        if tools_templates::by_id(&mut tx, id, false).await?.is_none() {
            missing.push(id.clone());
        }
    }
    if !missing.is_empty() {
        return Ok(Frame::ToolTemplateNotFound { templates: missing });
    }
    // Rule 4.
    let id = hash::template_id(&frame.template.hashed()).map_err(store::Error::Json)?;
    let new = agents_templates::New {
        id: id.clone(),
        template: frame.template,
        creator,
    };
    let made = agents_templates::create(&mut tx, &new).await?;
    let named = match authorizers::name(&mut tx, Namer::AgentTemplate(&id), &new.template.authorizer, &new.creator).await? {
        Ok(named) => named,
        Err(refused) => return Ok(refusal(refused)),
    };
    tx.commit().await?;
    authorizers::settle(civilization, &named).await;
    civilization.live.changed(Kind::AgentsTemplates);
    // Which tool templates are in use.
    civilization.live.changed(Kind::ToolsTemplates);
    Ok(match made {
        agents_templates::Created::Created => Frame::Created(id),
        agents_templates::Created::Exists => Frame::Exists(id),
    })
}

/// An authorizer that may not be named, as the answer.
fn refusal(refused: Refused) -> Frame {
    match refused {
        Refused::NotFound => Frame::AuthorizerNotFound,
        Refused::Error(why) => Frame::Error(reply::failure(&why)),
    }
}
