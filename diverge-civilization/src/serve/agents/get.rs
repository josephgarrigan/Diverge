//! Getting one agent.

use diverge_sdk::civilization::endpoints::agents::get::client::request;
use diverge_sdk::civilization::endpoints::agents::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Failure, state};
use crate::civilization::Civilization;
use crate::logs;
use crate::serve::reply;
use crate::store::agents;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the agent as a list reports it.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, Failure> {
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
        return Ok(Frame::NotFound);
    };
    let state = state(civilization, agent.id).await;
    drop(conn);
    let logs_index = logs::count(&civilization.store, agent.id).await?;
    Ok(Frame::Found(agent.report(state.active, state.deployed, logs_index)))
}
