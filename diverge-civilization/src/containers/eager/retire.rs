//! A tool whose record is gone: its keeping ended, its run stopped.

use std::sync::Arc;

use super::unkeep;
use crate::containers::lifecycle::End;
use crate::containers::{Key, ToolKey, stop};
use crate::civilization::{Civilization, Kind};

/// The tool's row went: if it was an eager tool kept, it is kept no more, its
/// supervisor stilled first so that nothing starts it again; its start,
/// if one is made now, is given up; its run,
/// if one is up, is stopped and taken down, whatever held it; and its
/// holds, which now hold nothing that could be served, are forgotten.
/// A tool with neither is nothing to do. This is the one end of a
/// tool's run that is not its idle clock's: a delete does not wait
/// for a tool to go idle.
pub async fn retire(civilization: &Arc<Civilization>, key: ToolKey) {
    unkeep(civilization, key).await;
    civilization.live.deleted(Key::Tool(key)).await;
    if let Some(run) = civilization.live.tool_run(key).await {
        run.end_as(End::Expected).await;
        run.handle.stop().await;
        run.handle.wait().await;
        stop::ended_tool(civilization, run).await;
    }
    civilization.live.holds(key).await.attached.send_replace(false);
    civilization.live.release_holds(key).await;
    civilization.live.changed(Kind::Tools);
}
