//! What follows a tool named, or named no more.

use std::sync::Arc;

use diverge_sdk::civilization::lifecycle::Cause;

use crate::civilization::{Civilization, Kind};
use crate::containers::eager;
use crate::store::ToolId;

/// The transaction that changed what names `changed` has committed: what
/// they expose is made what the records want, and each is told to read
/// who holds it anew, which starts an eager one that came to be named
/// and leaves one named no more to its idle clock.
///
/// Whether an exposure of theirs opened is not waited on here. One that
/// is not open keeps its tool from starting, and is what a request put to
/// it is then refused with.
pub async fn settle(civilization: &Arc<Civilization>, changed: &[ToolId]) {
    if changed.is_empty() {
        return;
    }
    crate::exposures::sync(civilization, Some(changed)).await;
    for tool in changed {
        eager::held(civilization, *tool, Cause::Authorizer).await;
    }
    civilization.live.changed(Kind::Tools);
}
