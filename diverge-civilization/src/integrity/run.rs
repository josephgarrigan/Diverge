//! The pass itself.

use chrono::Utc;
use futures_util::stream::{self, StreamExt as _, TryStreamExt as _};

use super::{Closed, Error, close, orphans, standing};
use crate::store::{AgentId, Store, ToolId, agents, tools};

/// How many runs are closed at once: each is a transaction, on a
/// connection of the records' own.
const AT_ONCE: usize = 8;

/// One run to close, and the index of its `deployed`.
#[derive(Debug, Clone, Copy)]
enum Open {
    /// An agent's.
    Agent(AgentId, i32),
    /// A tool's.
    Tool(ToolId, i32),
}

/// The civilization's state in `store` made whole: see
/// [`integrity`](super) for the rules and their order.
pub async fn run(store: &Store) -> Result<(), Error> {
    let mut left = Vec::new();
    {
        // One statement after another on the one connection.
        let mut conn = store.acquire().await?;
        // Rule 1.
        orphans(&mut conn).await?;
        left.extend(standing::<AgentId>(&mut conn, "diverge.agents").await?.into_iter().map(|(id, index)| Open::Agent(AgentId(id), index)));
        left.extend(standing::<ToolId>(&mut conn, "diverge.tools").await?.into_iter().map(|(id, index)| Open::Tool(ToolId(id), index)));
    }
    // Rules 2 and 3.
    stream::iter(left).map(|open| mend(store, open)).buffer_unordered(AT_ONCE).try_collect::<()>().await
}

/// One run closed, and its record told, in one transaction.
async fn mend(store: &Store, open: Open) -> Result<(), Error> {
    let mut tx = store.begin().await?;
    match open {
        Open::Agent(id, index) => {
            let Closed { provider, active } = close(&mut tx, id, index).await?;
            let now = Utc::now();
            agents::set_deployed(&mut tx, id, &provider, now).await?;
            if active {
                agents::set_active(&mut tx, id, now).await?;
            }
        }
        Open::Tool(key, index) => {
            let Closed { active, .. } = close(&mut tx, key, index).await?;
            let now = Utc::now();
            tools::set_deployed(&mut tx, key, now).await?;
            if active {
                tools::set_active(&mut tx, key, now).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}
