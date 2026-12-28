//! An agent's declarations settled after a start whose program
//! declared none.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;

use super::held;
use crate::containers::reap;
use crate::civilization::{Civilization, Kind};
use crate::store::{AgentId, tools};

/// The agent's container is up and its registration asked the civilization
/// for no deploy at all: the agent declares nothing — every tool it
/// had as a dependency declared no more, as a registration that
/// declared none would leave it — and each it has no more is told to
/// read who has it anew, or, where nothing has it any more, removed:
/// see [`reap`](reap::reap). What its record lists is left as it is.
/// A store that cannot be written leaves the holds as they were.
pub async fn settle(civilization: &Arc<Civilization>, agent: AgentId) {
    let outcome = async {
        let mut tx = civilization.store.begin().await?;
        let before = tools::of_agent(&mut tx, agent).await?;
        let templates: Vec<String> = before.iter().map(|tool| tool.template.clone()).collect();
        tools::lock_all(&mut tx, &templates).await?;
        let left = tools::holds::undeclare_except(&mut tx, agent, &[]).await?;
        let templates: Vec<String> = before.into_iter().filter(|tool| left.contains(&tool.id)).map(|tool| tool.template).collect();
        let removed = reap::reap(civilization, &mut tx, &templates).await?;
        tx.commit().await?;
        Ok::<_, crate::store::Error>((left, removed))
    }
    .await;
    let Ok((left, removed)) = outcome else {
        return;
    };
    if left.is_empty() {
        return;
    }
    // A tool the agent declares no more exposes nothing on its
    // account.
    crate::exposures::sync_soon(civilization);
    let left: Vec<_> = left.into_iter().filter(|id| !removed.contains(id)).collect();
    reap::gone(civilization, removed).await;
    for id in left {
        held(civilization, id, Cause::Attachment).await;
    }
    civilization.live.changed(Kind::Tools);
}
