//! The tool a request names: its row, and its run.

use std::sync::Arc;

use diverge_sdk::civilization::reference;
use sqlx::PgConnection;

use crate::containers::ToolRun;
use crate::civilization::Civilization;
use crate::store::tools::Tool;
use crate::store::{self, tools};

/// The tool the reference names, if it is on record — its template
/// under its owner — with its run, if its container is up: nothing
/// for a template that is none or an owner it has no tool under.
/// With `lock`, the row is locked for the transaction. Nothing is
/// started here: a request that needs the container up deploys it
/// after it is judged, by
/// [`open_tool`](crate::serve::files::open_tool).
pub async fn resolve(
    conn: &mut PgConnection,
    civilization: &Civilization,
    reference: &reference::Tool,
    lock: bool,
) -> Result<Option<(Tool, Option<Arc<ToolRun>>)>, store::Error> {
    let Some(tool) = tools::by_reference(conn, reference, lock).await? else {
        return Ok(None);
    };
    let run = civilization.live.tool_run(tool.id).await;
    Ok(Some((tool, run)))
}
