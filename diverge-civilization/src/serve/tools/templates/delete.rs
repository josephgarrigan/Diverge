//! Deleting a tool template.

use diverge_sdk::civilization::grant::tools_templates::Over;
use diverge_sdk::civilization::endpoints::tools::templates::delete::client::request;
use diverge_sdk::civilization::endpoints::tools::templates::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::database;
use diverge_sdk::civilization::endpoints::postgres::compartments::Kind as Of;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, tools_templates};
use super::in_use;

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `delete` grant at all; `NotFound`; `Forbidden`
/// for a template the grants do not reach; `InUse` while some tool
/// was made from it; else the template deleted — its compartment of
/// the database dropped with its every table, its row kept, so one
/// made anew is this one again, with a fresh compartment. Its image's
/// compartment stays: that goes by a delete of its own.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(standing) = Standing::of(&mut tx, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::tools_templates::holds(&standing, Over::Delete) {
        return Ok(Frame::Forbidden);
    }
    // The template's lock first: what makes a tool of it holds the
    // same, so none is made while this looks for one.
    store::tools::lock(&mut tx, &frame.id).await?;
    let Some(record) = tools_templates::by_id(&mut tx, &frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    let held = store::in_use::tools_templates(&mut tx).await?;
    let used = in_use(&held, &record);
    if !judge::tools_templates::over(&standing, Over::Delete, &record, used) {
        return Ok(Frame::Forbidden);
    }
    if used {
        return Ok(Frame::InUse);
    }
    database::remove(civilization, &mut tx, &database::template_of(Of::Tool, &record.id)).await?;
    tools_templates::delete(&mut tx, &record.id).await?;
    tx.commit().await?;
    // The compartments' databases and roles go once their records
    // have. A drop that fails stays to be dropped, and the next one,
    // or the next start, finishes it: the delete is done either way.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    civilization.live.changed(Kind::ToolsTemplates);
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Deleted)
}
