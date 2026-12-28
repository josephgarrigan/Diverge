//! Creating a agent template.

use diverge_sdk::civilization::endpoints::agents::templates::create::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents_templates};
use crate::store::hash;

/// Answer the create and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` without the `create` grant; else the template's id —
/// the hash of its own compact JSON — with `Created` when the civilization
/// made it, or made it again after a delete, and `Exists` when it was
/// there, the same id either way.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::agents_templates::create(&standing) {
        return Ok(Frame::Forbidden);
    }
    let id = hash::template_id(&frame.template.hashed()).map_err(store::Error::Json)?;
    let new = agents_templates::New {
        id: id.clone(),
        template: frame.template,
        creator: standing.creator.clone(),
    };
    let made = agents_templates::create(&mut tx, &new).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::AgentsTemplates);
    Ok(match made {
        agents_templates::Created::Created => Frame::Created(id),
        agents_templates::Created::Exists => Frame::Exists(id),
    })
}
