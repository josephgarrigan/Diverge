//! One HTTP request to the frontend of a tool's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::frontend::client::request;
use diverge_sdk::civilization::endpoints::tools::frontend::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::door;
use crate::containers::Door;
use crate::civilization::Civilization;
use crate::judge::Who;

/// Send the request, serve its answer and its body, and finish the
/// scope: [`door::handle`], through the tool's frontend.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    door::handle::<Frame>(scope, frame.tool, frame.head, who, civilization, Door::Frontend).await;
}
