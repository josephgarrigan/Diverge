//! A container opened for one file operation.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;

use crate::containers::{self, Opened, StartError};
use crate::civilization::Civilization;
use crate::store::ToolId;
use crate::store::agents::Agent;

/// The agent's container, started if it was not up — `cause` being
/// what started it — with the use
/// held on it for as long as the [`Opened`] lives: the idle clock stops
/// it `idle_seconds` after the use and every other one are over.
pub async fn open_agent(civilization: &Arc<Civilization>, agent: &Agent, cause: Cause) -> Result<Opened, String> {
    containers::agent(civilization, agent, cause)
        .await
        .map(|run| {
            let using = run.file_use();
            Opened::Agent(run, using)
        })
        .map_err(|error| error.to_string())
}

/// The tool's container, deployed if it was not up as
/// [`use_tool`](containers::use_tool) deploys one —
/// `cause` being what deployed it — with the use held on it for as
/// long as the [`Opened`] lives: a hold, not work — it makes the tool
/// neither active nor busy, and the tool's idle clock stops it
/// `idle_seconds` after this and every other hold are over. A tool
/// that is on record no more is
/// [`StartError::Gone`], which a request answers as not found.
pub async fn open_tool(civilization: &Arc<Civilization>, id: ToolId, cause: Cause) -> Result<Opened, StartError> {
    let run = containers::use_tool(civilization, id, cause).await?;
    let using = run.file_use();
    Ok(Opened::Tool(run, Some(using)))
}
