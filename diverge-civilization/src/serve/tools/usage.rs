//! How much a tool's container is using.

use std::sync::Arc;

use diverge_sdk::civilization::grant::tools::Over;
use diverge_sdk::civilization::reference;
use diverge_sdk::civilization::usage::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::facts::reaches;
use super::resolve::resolve;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::serve::usage::{self, Which};
use crate::store;

/// Answer, and finish the scope.
pub async fn handle(scope: ScopeHandle, tool: reference::Tool, which: Which, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(&scope, &tool, which, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `usage` grant at all; `NotFound` for a tool
/// that is none; `Forbidden` for a tool the grants do not reach;
/// `NotDeployed` for one whose container is not up, which nothing
/// here deploys; else the provider's answer (see
/// [`usage::of_tool`]).
async fn serve(scope: &ScopeHandle, reference: &reference::Tool, which: Which, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools::holds(&standing, Over::Usage) {
        return Ok(Frame::Forbidden);
    }
    let Some((tool, run)) = resolve(&mut conn, civilization, reference, false).await? else {
        return Ok(Frame::NotFound);
    };
    let reached = reaches(&mut conn, civilization, &standing, Over::Usage, &tool).await?;
    drop(conn);
    if !reached {
        return Ok(Frame::Forbidden);
    }
    scope.allowed().await;
    let Some(run) = run else {
        return Ok(Frame::NotDeployed);
    };
    Ok(usage::of_tool(civilization, &run, which).await)
}
