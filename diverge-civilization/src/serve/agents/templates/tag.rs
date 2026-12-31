//! Tagged: the tags on a agent template.

use diverge_sdk::civilization::endpoints::agents::templates::tag::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::tag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, agents_templates, tags};

/// Answer the tag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags on the template, and an empty list changing
/// nothing.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = agents_templates::by_id(&mut tx, &frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    agents_templates::set_tags(&mut tx, &record.id, &tags::with(&record.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::AgentsTemplates);
    Ok(Frame::Tagged)
}
