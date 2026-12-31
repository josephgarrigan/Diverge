//! How much an agent's container is using.

use std::sync::Arc;

use diverge_sdk::civilization::reference;
use diverge_sdk::civilization::usage::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::reply;
use crate::serve::usage::{self, Which};
use crate::store::{self, agents};

/// Answer, and finish the scope.
pub async fn handle(scope: ScopeHandle, agent: reference::Agent, which: Which, civilization: &Arc<Civilization>) {
    let answer = match serve(&agent, which, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; `NotDeployed` for one whose container is not up, which
/// nothing here starts; else the provider's answer (see
/// [`usage::of_agent`]).
async fn serve(reference: &reference::Agent, which: Which, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, reference, false).await? else {
        return Ok(Frame::NotFound);
    };
    drop(conn);
    let Some(run) = civilization.live.agent_run(agent.id).await else {
        return Ok(Frame::NotDeployed);
    };
    Ok(usage::of_agent(civilization, &run, which).await)
}
