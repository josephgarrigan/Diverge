//! Tagged: the tags on a tool.

use diverge_sdk::civilization::endpoints::tools::tag::client::request;
use diverge_sdk::civilization::endpoints::tools::tag::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::resolve;
use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::store::{self, tools, tags};

/// Answer the tag and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the tags on the tool, and an empty list changing
/// nothing.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some((tool, _)) = resolve(&mut tx, civilization, &frame.tool, true).await? else {
        return Ok(Frame::NotFound);
    };
    tools::set_tags(&mut tx, tool.id, &tags::with(&tool.tags, &frame.tags)).await?;
    tx.commit().await?;
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Tagged)
}
