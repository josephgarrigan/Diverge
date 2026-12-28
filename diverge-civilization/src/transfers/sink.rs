//! Where a transfer lands, resolved.

use std::sync::Arc;

use diverge_sdk::civilization::transfer::Destination;

use super::Fail;
use diverge_sdk::civilization::lifecycle::Cause;

use crate::containers::{self, Opened, StartError};
use crate::civilization::Civilization;
use crate::store::agents;

/// The destination as something that takes files: a path in a
/// container, opened for the operation; a tool on record has the
/// operation in flight into it for as long as this lives.
pub struct Sink {
    /// The container.
    pub opened: Opened,
    /// The path in it.
    pub path: Vec<String>,
}

impl Sink {
    /// The destination resolved: its agent or tool found and started, or joined, for the operation,
    /// deployed by the transfer where it was down; `NoDestination` for one that is none.
    pub async fn resolve(civilization: &Arc<Civilization>, destination: Destination) -> Result<Sink, Fail> {
        match destination {
            Destination::Agent { agent, path } => {
                let record = {
                    let mut conn = civilization.store.acquire().await.map_err(|error| Fail::Error(error.to_string()))?;
                    agents::by_reference(&mut conn, &agent, false)
                        .await
                        .map_err(|error| Fail::Error(error.to_string()))?
                };
                let Some(record) = record else {
                    return Err(Fail::NoDestination);
                };
                let run = containers::agent(civilization, &record, Cause::Transfer).await.map_err(|error| Fail::Error(error.to_string()))?;
                Ok(Sink {
                    opened: {
                        let using = run.file_use();
                        Opened::Agent(run, using)
                    },
                    path,
                })
            }
            Destination::Tool { tool, path } => {
                let record = {
                    let mut conn = civilization.store.acquire().await.map_err(|error| Fail::Error(error.to_string()))?;
                    crate::store::tools::by_reference(&mut conn, &tool, false)
                        .await
                        .map_err(|error| Fail::Error(error.to_string()))?
                };
                let Some(record) = record else {
                    return Err(Fail::NoDestination);
                };
                let run = match containers::use_tool(civilization, record.id, Cause::Transfer).await {
                    Ok(run) => run,
                    Err(StartError::Gone) => return Err(Fail::NoDestination),
                    Err(error) => return Err(Fail::Error(error.to_string())),
                };
                Ok(Sink {
                    opened: {
                        let using = run.file_use();
                        Opened::Tool(run, Some(using))
                    },
                    path,
                })
            }
        }
    }
}
