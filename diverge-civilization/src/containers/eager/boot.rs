//! Every eager tool brought up at the civilization's start.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;

use super::{held, keep_agent};
use crate::civilization::Civilization;
use crate::store::{self, agents, tools};

/// At the civilization's start: every eager tool an agent has, or something names its authorizer, is kept — its supervisor starts its
/// container, as a restart. One with neither is left as it is:
/// nothing holds it, and it is down until something uses it. Every eager agent
/// on record is kept as well, its supervisor starting its container,
/// as a restart.
pub async fn boot(civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let kept = {
        let mut conn = civilization.store.acquire().await?;
        let mut kept = Vec::new();
        for tool in tools::all(&mut conn).await? {
            if tool.is_eager() && (tools::holds::held(&mut conn, tool.id).await? || tools::named::is(&mut conn, tool.id).await?) {
                kept.push(tool.id);
            }
        }
        kept
    };
    for key in kept {
        held(civilization, key, Cause::Restart).await;
    }
    let eager = {
        let mut conn = civilization.store.acquire().await?;
        agents::eager(&mut conn).await?
    };
    for id in eager {
        keep_agent(civilization, id, Cause::Restart).await;
    }
    Ok(())
}
