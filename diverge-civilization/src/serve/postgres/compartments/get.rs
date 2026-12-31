//! Getting one compartment.

use diverge_sdk::civilization::endpoints::postgres::compartments::get::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{deletable, find};
use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the compartment, as a list reports it.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(entry) = find(&mut conn, &frame.compartment, false).await? else {
        return Ok(Frame::NotFound);
    };
    let deletable = deletable(&mut conn, &entry).await?;
    let connections = civilization.live.connections_through(&entry.compartment).await;
    Ok(Frame::Found(entry.report(deletable, connections)))
}
