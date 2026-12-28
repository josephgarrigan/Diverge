//! An interactive shell in a tool's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::terminal::client::request;
use diverge_sdk::civilization::endpoints::tools::terminal::server::response::Frame;
use diverge_sdk::civilization::grant::tools::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::facts::reaches;
use super::resolve::resolve;
use crate::containers::StartError;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::{files, reply};
use crate::store;

/// Open the terminal, serve it until it ends, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `Forbidden` with no `exec` grant at all; `NotFound` for a tool that
/// is none, or gone since; `Forbidden`
/// for a tool the grants do not reach; else the tool's container
/// deployed if it was down (see [`files::open_tool`]), which
/// failing is the `Error`, and the terminal (see
/// [`files::terminal`]), the run held up while it is open.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::tools::holds(&standing, Over::Exec) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    let reached = reaches(&mut conn, civilization, &standing, Over::Exec, &tool).await?;
    drop(conn);
    if !reached {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    scope.allowed().await;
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
