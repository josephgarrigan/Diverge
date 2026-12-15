//! Every eager tool brought up at the daemon's start.

use std::sync::Arc;

use diverge_sdk::daemon::lifecycle::Cause;

use super::{held, keep_agent};
use crate::daemon::Daemon;
use crate::store::{self, agents, tools};

/// At the daemon's start: every eager tool an agent has, declared or
/// listed, is kept — its supervisor starts its
/// container, as a restart. One no agent has is left as it is:
/// nothing holds it, and the reaping that follows removes it. Every eager agent
/// on record is kept as well, its supervisor starting its container,
/// as a restart.
pub async fn boot(daemon: &Arc<Daemon>) -> Result<(), store::Error> {
    let kept = {
        let mut conn = daemon.store.acquire().await?;
        let mut kept = Vec::new();
        for tool in tools::all(&mut conn).await? {
            if tool.is_eager() && tools::holds::held(&mut conn, tool.id).await? {
                kept.push(tool.id);
            }
        }
        kept
    };
    for key in kept {
        held(daemon, key, Cause::Restart).await;
    }
    let eager = {
        let mut conn = daemon.store.acquire().await?;
        agents::eager(&mut conn).await?
    };
    for id in eager {
        keep_agent(daemon, id, Cause::Restart).await;
    }
    Ok(())
}
