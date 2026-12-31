//! Deleting a tool.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::delete::client::request;
use diverge_sdk::civilization::endpoints::tools::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{load, resolve};
use crate::civilization::Civilization;
use crate::containers;
use crate::serve::reply;
use crate::store::{self, agents, tools};

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// Delete the tool. The rules:
///
/// 1. `NotFound` for a tool that is none.
/// 2. **Not while an agent has it**, by its template or attached, **or an account
///    or a template names it its authorizer**: `InUse`, with all of
///    those. It is read under the template's lock, which what
///    gives an agent a tool, and what names one, takes too, so nothing
///    comes to hold it before it is gone.
/// 3. **The records in one transaction**: the tool, and its `instance`
///    compartment. Its events go with its row.
/// 4. **Then what is live of it**: its run stopped, whatever is being
///    done in it, its compartment's database dropped, its log removed
///    and every watch on it ended: see [`gone`](containers::gone).
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    // Rule 1.
    tools::lock(&mut tx, &frame.tool.template).await?;
    let Some((tool, _)) = resolve(&mut tx, civilization, &frame.tool, true).await? else {
        return Ok(Frame::NotFound);
    };
    let Some(loaded) = load(&mut tx, civilization, &tool).await? else {
        return Ok(Frame::NotFound);
    };
    // Rule 2.
    let named = tools::named::of(&mut tx, &[tool.id]).await?;
    if !loaded.agents.is_empty() || !named.is_empty() {
        return Ok(Frame::InUse {
            agents: loaded.agents,
            named,
        });
    }
    // Rule 3.
    let owner = match tool.owner_agent {
        Some(id) => agents::by_id(&mut tx, id, false).await?,
        None => None,
    };
    containers::remove(civilization, &mut tx, &tool, owner.as_ref()).await?;
    tx.commit().await?;
    // Rule 4.
    containers::gone(civilization, vec![tool.id]).await;
    Ok(Frame::Deleted)
}
