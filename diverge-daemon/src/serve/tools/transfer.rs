//! Transferring a file or a directory out of a tool's
//! container.

use std::sync::Arc;

use diverge_sdk::daemon::endpoints::tools::transfer::client::request;
use diverge_sdk::daemon::endpoints::tools::transfer::server::response::Frame;
use diverge_sdk::daemon::grant::tools::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{reaches, resolve};
use crate::containers::StartError;
use crate::content;
use crate::daemon::Daemon;
use crate::judge::{self, Standing, Who};
use crate::serve::files::{Judged, judged};
use crate::serve::reply;
use crate::store;
use crate::transfers::{self, Fail, Source};

/// Answer the transfer and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Arc<Daemon>) {
    let answer = match serve(&scope, frame, who, daemon).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `transfer` grant at all; `NotFound` for a
/// template that is none, an owner it has no tool for, a tool gone
/// since, or a path at which nothing is; `Forbidden` for a
/// template the grants do not reach, or a destination they do not;
/// `NoDestination`; `Held` for a destination volume that is held; else
/// the tool's container deployed if it was down (see
/// [`open_tool`](crate::serve::files::open_tool)), which
/// failing is the `Error`, the copy — through the provider when both
/// ends run on it — and `Transferred`, the run held up while it is
/// made.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, daemon: &Arc<Daemon>) -> Result<Frame, store::Error> {
    let mut conn = daemon.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools::holds(&standing, Over::Transfer) {
        return Ok(Frame::Forbidden);
    }
    let Some((tool, _)) = resolve(&mut conn, daemon, &frame.tool, false).await? else {
        return Ok(Frame::NotFound);
    };
    if !reaches(&mut conn, daemon, &standing, Over::Transfer, &tool).await? {
        return Ok(Frame::Forbidden);
    }
    if content::inside(&frame.path).is_err() {
        return Ok(Frame::NotFound);
    }
    match judged(&mut conn, daemon, &standing, &frame.to).await? {
        Judged::Allowed => {}
        Judged::Forbidden => return Ok(Frame::Forbidden),
        Judged::NoDestination => return Ok(Frame::NoDestination),
        Judged::Error(error) => return Ok(Frame::Error(reply::failure(&error))),
    }
    scope.allowed().await;
    drop(conn);
    let opened = match crate::serve::files::open_tool(daemon, tool.id, diverge_sdk::daemon::lifecycle::Cause::Transfer).await {
        Ok(opened) => opened,
        Err(StartError::Gone) => return Ok(Frame::NotFound),
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    opened.touch();
    Ok(match transfers::copy(daemon, scope, Source::Opened(opened), &frame.path, frame.to).await {
        Ok(()) => Frame::Transferred,
        Err(Fail::NotFound) => Frame::NotFound,
        Err(Fail::NoDestination) => Frame::NoDestination,
        Err(Fail::Held) => Frame::Held,
        Err(fail) => Frame::Error(reply::failure(&fail)),
    })
}
