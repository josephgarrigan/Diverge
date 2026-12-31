//! An interactive shell in a tool's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::terminal::client::request;
use diverge_sdk::civilization::endpoints::tools::terminal::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::resolve::resolve;
use crate::containers::StartError;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store;

/// Open the terminal, serve it until it ends, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `NotFound` for a tool that is none, or gone since; else the tool's
/// container deployed if it was down (see [`files::open_tool`]), which
/// failing is the `Error`, and the terminal (see [`files::terminal`]),
/// the run held up while it is open.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    drop(conn);
    let opened = match files::open_tool(civilization, tool.id, diverge_sdk::civilization::lifecycle::Cause::Terminal).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => {
            reply::reply(scope, &Frame::NotFound).await;
            return Ok(());
        }
        Err(error) => {
            reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    opened.touch();
    if let Err(error) = files::terminal::<Frame>(scope, &opened, frame.size).await {
        reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
    }
    Ok(())
}
