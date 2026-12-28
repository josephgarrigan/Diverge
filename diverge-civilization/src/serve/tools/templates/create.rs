//! Creating a tool template.

use diverge_sdk::civilization::endpoints::tools::templates::create::client::request;
use diverge_sdk::civilization::endpoints::tools::templates::create::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, tools_templates};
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
///
/// What the template exposes is checked before it is made: a list of
/// exposures as [`check`](crate::exposures::check) holds one — a path
/// that is one, a provider on record, no two alike. From its create
/// until its delete the template holds every provider its exposures
/// name: see [`in_use`](store::providers::in_use).
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools_templates::create(&standing) {
        return Ok(Frame::Forbidden);
    }
    if let Some(why) = crate::exposures::check(&mut tx, &frame.template.expose).await? {
        return Ok(Frame::Error(reply::failure(&why)));
    }
    let id = hash::template_id(&frame.template.hashed()).map_err(store::Error::Json)?;
    let new = tools_templates::New {
        id: id.clone(),
        template: frame.template,
        creator: standing.creator.clone(),
    };
    let made = tools_templates::create(&mut tx, &new).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::ToolsTemplates);
    Ok(match made {
        tools_templates::Created::Created => Frame::Created(id),
        tools_templates::Created::Exists => Frame::Exists(id),
    })
}
