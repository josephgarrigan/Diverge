//! Transferring a file or a directory out of an agent's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::transfer::client::request;
use diverge_sdk::civilization::endpoints::agents::transfer::server::response::Frame;
use diverge_sdk::civilization::grant::agents::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::state;
use crate::content;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::files::{Judged, judged};
use crate::serve::{files, reply};
use crate::store::{self, agents};
use crate::transfers::{self, Fail, Source};

/// Answer the transfer and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(&scope, frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `transfer` grant at all; `NotFound`;
/// `Forbidden` for an agent the grants do not reach, or a destination
/// they do not; `NoDestination`; the container started if it was not
/// up, which failing is the `Error`; `NotFound` for a path at which
/// nothing is; else the
/// copy — through the provider when both ends run on it — and
/// `Transferred`.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::agents::holds(&standing, Over::Transfer) {
        return Ok(Frame::Forbidden);
    }
    let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
        return Ok(Frame::NotFound);
    };
    if !judge::agents::over(&standing, Over::Transfer, &agent, state(civilization, agent.id).await) {
        return Ok(Frame::Forbidden);
    }
    if content::inside(&frame.path).is_err() {
        return Ok(Frame::NotFound);
    }
    match judged(&mut conn, civilization, &standing, &frame.to).await? {
        Judged::Allowed => {}
        Judged::Forbidden => return Ok(Frame::Forbidden),
        Judged::NoDestination => return Ok(Frame::NoDestination),
    }
    scope.allowed().await;
    drop(conn);
    let opened = match files::open_agent(civilization, &agent, diverge_sdk::civilization::lifecycle::Cause::Transfer).await {
        Ok(opened) => opened,
        Err(error) => return Ok(Frame::Error(reply::failure(&error))),
    };
    opened.touch();
    let outcome = transfers::copy(civilization, scope, Source(opened.clone()), &frame.path, frame.to).await;
    Ok(match outcome {
        Ok(()) => Frame::Transferred,
        Err(Fail::NotFound) => Frame::NotFound,
        Err(Fail::NoDestination) => Frame::NoDestination,
        Err(fail) => Frame::Error(reply::failure(&fail)),
    })
}
