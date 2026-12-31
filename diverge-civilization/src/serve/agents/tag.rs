//! Tagging an agent.

use diverge_sdk::civilization::endpoints::agents::tag::client::request;
use diverge_sdk::civilization::endpoints::agents::tag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, agents, tags};

/// Answer the tag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags on the agent, a tag held already held still.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(agent) = agents::by_reference(&mut tx, &frame.agent, true).await? else {
        return Ok(Frame::NotFound);
    };
    agents::set_tags(&mut tx, agent.id, &tags::with(&agent.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::Agents);
    Ok(Frame::Tagged)
}
