//! How much a tool's container is using.

use std::sync::Arc;

use diverge_sdk::civilization::reference;
use diverge_sdk::civilization::usage::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::resolve::resolve;
use crate::civilization::Civilization;
use crate::serve::reply;
use crate::serve::usage::{self, Which};
use crate::store;

/// Answer, and finish the scope.
pub async fn handle(scope: ScopeHandle, tool: reference::Tool, which: Which, civilization: &Arc<Civilization>) {
    let answer = match serve(&tool, which, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound` for a tool that is none; `NotDeployed` for one whose
/// container is not up, which nothing here deploys; else the provider's
/// answer (see [`usage::of_tool`]).
async fn serve(reference: &reference::Tool, which: Which, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((_, run)) = resolve(&mut conn, civilization, reference, false).await? else {
        return Ok(Frame::NotFound);
    };
    drop(conn);
    let Some(run) = run else {
        return Ok(Frame::NotDeployed);
    };
    Ok(usage::of_tool(civilization, &run, which).await)
}
