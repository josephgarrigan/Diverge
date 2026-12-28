//! Untagging a compartment.

use diverge_sdk::civilization::endpoints::postgres::compartments::untag::client::request;
use diverge_sdk::civilization::endpoints::postgres::compartments::untag::server::response::Frame;
use diverge_sdk::civilization::grant::Tagging;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{deletable, find};
use crate::civilization::{Civilization, Kind};
use crate::judge::filter::postgres_compartments::Facts;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, postgres_compartments, tags};

/// Answer the untag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `untag` grant at all; `NotFound`; `Forbidden`
/// for a compartment the grants do not reach, or a tag the grant does
/// not cover; else the tags off the compartment.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::postgres_compartments::holds_tagging(&standing, Tagging::Untag) {
        return Ok(Frame::Forbidden);
    }
    let Some(entry) = find(&mut tx, &frame.compartment, true).await? else {
        return Ok(Frame::NotFound);
    };
    let deletable = deletable(&mut tx, &entry).await?;
    if !judge::postgres_compartments::tagging(&standing, Tagging::Untag, &Facts { entry: &entry, deletable }, &frame.tags) {
        return Ok(Frame::Forbidden);
    }
    postgres_compartments::set_tags(&mut tx, &entry.role, &tags::without(&entry.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Untagged)
}
