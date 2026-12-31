//! Transferring a file or a directory out of an agent's container.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::transfer::client::request;
use diverge_sdk::civilization::endpoints::agents::transfer::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::content;
use crate::civilization::Civilization;
use crate::serve::{files, reply};
use crate::store::{self, agents};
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

/// `NotFound`; `NoDestination`; the container started if it was not up,
/// which failing is the `Error`; `NotFound` for a path at which nothing
/// is; else the copy — through the provider when both ends run on it —
/// and `Transferred`.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
        return Ok(Frame::NotFound);
    };
    if content::inside(&frame.path).is_err() {
        return Ok(Frame::NotFound);
    }
    if !files::there(&mut conn, civilization, &frame.to).await? {
        return Ok(Frame::NoDestination);
    }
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
