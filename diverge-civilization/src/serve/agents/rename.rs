//! Renaming an agent, whatever it is doing.

use diverge_sdk::civilization::endpoints::agents::rename::client::request;
use diverge_sdk::civilization::endpoints::agents::rename::server::response::Frame;
use diverge_sdk::civilization::grant::agents::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::state;
use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents};

/// Answer the rename and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The rename, whole. The rules, in the order they are answered:
///
/// 1. `Forbidden` with no `rename` grant over agents at all;
///    `NotFound` for an agent that is none; `Forbidden` for one the
///    grants do not reach.
/// 2. A name that is the agent's already is `Renamed`, nothing done.
/// 3. `InUse` for a name another agent has, and nothing changed.
/// 4. **No start is waited for, and none reads an old name.** The name
///    changes hands under the name guard, from the write to the moment
///    whatever runs says the new one: rule 8 of
///    [`Arrivals`](crate::containers::Arrivals), and rule 2 of
///    [`Called`](crate::containers::Called). The guard is taken with
///    the transaction in hand, and nothing is acquired under it.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    // Rule 1.
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::agents::holds(&standing, Over::Rename) {
        return Ok(Frame::Forbidden);
    }
    let Some(agent) = agents::by_reference(&mut tx, &frame.agent, true).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::agents::over(&standing, Over::Rename, &agent, state(civilization, agent.id).await) {
        return Ok(Frame::Forbidden);
    }
    // Rule 2.
    if frame.name == agent.name {
        return Ok(Frame::Renamed);
    }
    // Rule 4.
    let renaming = civilization.live.arrivals.renaming().await;
    // Rule 3.
    if let agents::Updated::InUse = agents::rename(&mut tx, agent.id, frame.name.as_deref()).await? {
        return Ok(Frame::InUse);
    }
    tx.commit().await?;
    civilization.live.renamed(agent.id, frame.name).await;
    drop(renaming);
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Renamed)
}
