//! Getting one tool.

use diverge_sdk::daemon::endpoints::tools::get::client::request;
use diverge_sdk::daemon::endpoints::tools::get::server::response::Frame;
use diverge_sdk::daemon::grant::tools::Over;
use diverge_sdk::daemon::reference;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{load, load_remote, resolve};
use crate::daemon::Daemon;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, tools};

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Daemon) {
    let answer = match serve(frame, who, daemon).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all; `NotFound`; `Forbidden` for
/// a tool the grants do not reach; `Forbidden` for a request whose
/// `arguments` is `true` and a tool no `arguments` grant reaches; else
/// the tool as a list reports it, its template's arguments with it
/// exactly when the request's `arguments` is `true`.
async fn serve(frame: request::Frame, who: Who, daemon: &Daemon) -> Result<Frame, store::Error> {
    let mut conn = daemon.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    // Another daemon's tool, which an agent here lists: what this
    // daemon knows of it, and no template to show the arguments of.
    if let reference::Owner::Daemon(place) = &frame.tool.owner {
        let Some(tool) = tools::remote_by_place(&mut conn, &frame.tool.template, place).await? else {
            return Ok(Frame::NotFound);
        };
        let loaded = load_remote(&mut conn, daemon, &tool).await?;
        if !judge::tools::over(&standing, Over::Get, &loaded.facts(&tool)) {
            return Ok(Frame::Forbidden);
        }
        return Ok(Frame::Found(loaded.report(&tool)));
    }
    let Some((tool, _)) = resolve(&mut conn, daemon, &frame.tool, false).await? else {
        return Ok(Frame::NotFound);
    };
    let Some(loaded) = load(&mut conn, daemon, &tool).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::tools::over(&standing, Over::Get, &loaded.facts(&tool)) {
        return Ok(Frame::Forbidden);
    }
    if frame.arguments && !judge::tools::over(&standing, Over::Arguments, &loaded.facts(&tool)) {
        return Ok(Frame::Forbidden);
    }
    let mut reported = loaded.report(&tool, frame.arguments);
    reported.exposures = daemon.exposures.shown(tool.id).await;
    Ok(Frame::Found(reported))
}
