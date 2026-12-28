//! One run per tool: deployed for the first thing that uses it,
//! held up as [`idle_tool`](super::idle_tool) states, and undeployed by
//! its idle clock `idle_seconds` after the last hold left and its last
//! use.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;

use super::{StartError, ToolKey, ToolRun, deploy, eager};
use crate::civilization::Civilization;
use crate::store::tools;

/// The tool's run: deployed now if it was not running,
/// `cause` being what deployed it, and touched if it was. Nothing is
/// held by this: whoever uses the run takes the hold its use is — an
/// [`Inflight`](super::Inflight) guard, a file use, an agent's hold. The
/// rules, by what the tool is:
///
/// 1. **Running.** The run live under its row is the answer, claimed:
///    touched under the gate its idle clock decides under — see
///    [`ToolRun::claim`](super::ToolRun::claim).
/// 1a. **Ending.** A run live under its row whose end is said already —
///    its idle clock ran out as this use came — is waited for until it
///    is gone, and the tool is then started again by the rules below.
/// 2. **Gone.** A row that is not on record is
///    [`StartError::Gone`], and so is a tool of one agent whose agent
///    is not on record.
/// 3. **Eager, with an agent that has it.** It is kept by its
///    supervisor, which starts it: who has it is read anew, and
///    its next start is waited for.
/// 4. **Eager with none, or lazy of the `template` scope.**
///    Deployed alone.
/// 5. **Lazy of the `instance` scope.** Deployed
///    alone, its agent left as it is, running or not.
pub async fn use_tool(civilization: &Arc<Civilization>, id: ToolKey, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    // Rule 1.
    if let Some(run) = civilization.live.tool_run(id).await {
        if run.claim().await {
            return Ok(run);
        }
        // Rule 1a: a run being taken down — its idle clock ran out
        // as this use came — is waited out, and the tool started
        // again below, so the use is put to a run that stays.
        run.gone().await;
    }
    // Rule 2.
    let found = {
        let mut conn = civilization.store.acquire().await?;
        tools::by_id(&mut conn, id, false).await?
    };
    let Some(tool) = found else {
        return Err(StartError::Gone);
    };
    if tool.is_eager() {
        eager::held(civilization, id, cause).await;
        // Rule 3.
        if civilization.live.eager_state(id).await.is_some() {
            eager::up(civilization, id).await.map_err(StartError::Run)?;
            return civilization.live.tool_run(id).await.ok_or_else(|| StartError::Run("the eager tool is not running now".to_string()));
        }
        // Rule 4.
        return deploy::tool(civilization, &tool, cause).await;
    }
    // Rules 4 and 5.
    deploy::tool(civilization, &tool, cause).await
}
