//! Transferring a file or a directory out of a tool's
//! container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::tools::transfer::client::request;
use diverge_sdk::civilization::endpoints::tools::transfer::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::resolve;
use crate::containers::StartError;
use crate::content;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store;
use crate::transfers::{self, Fail, Source};

/// Answer the transfer and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(&scope, frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound` for a template that is none, an owner it has no tool for, a
/// tool gone since, or a path at which nothing is; `NoDestination`; else
/// the tool's container deployed if it was down (see
/// [`open_tool`](crate::serve::files::open_tool)), which failing is the
/// `Error`, the copy — through the provider when both ends run on it —
/// and `Transferred`, the run held up while it is made.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some((tool, _)) = resolve(&mut conn, civilization, &frame.tool, false).await? else {
        return Ok(Frame::NotFound);
    };
    if content::inside(&frame.path).is_err() {
        return Ok(Frame::NotFound);
    }
    if !files::there(&mut conn, civilization, &frame.to).await? {
        return Ok(Frame::NoDestination);
    }
    drop(conn);
    let opened = match files::open_tool(civilization, tool.id, diverge_sdk::civilization::lifecycle::Cause::Transfer).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => return Ok(Frame::NotFound),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    opened.touch();
    Ok(match transfers::copy(civilization, scope, Source(opened), &frame.path, frame.to).await {
        Ok(()) => Frame::Transferred,
        Err(Fail::NotFound) => Frame::NotFound,
        Err(Fail::NoDestination) => Frame::NoDestination,
        Err(fail) => Frame::Error(reply::failure(&fail)),
    })
}
