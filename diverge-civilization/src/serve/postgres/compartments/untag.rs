//! Untagging a compartment.

use diverge_sdk::civilization::endpoints::postgres::compartments::untag::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::untag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::find;
use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, postgres_compartments, tags};

/// Answer the untag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags off the compartment.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(entry) = find(&mut tx, &frame.compartment, true).await? else {
        return Ok(Frame::NotFound);
    };
    postgres_compartments::set_tags(&mut tx, &entry.role, &tags::without(&entry.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Untagged)
}
