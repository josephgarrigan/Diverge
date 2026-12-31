//! Deleting a agent template.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::templates::delete::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::delete::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::authorizers;
use crate::civilization::{Civilization, Kind};
use crate::serve::reply;
use crate::database;
use crate::store::tools::named::{self, Namer};
use crate::store::{self, agents_templates};
use diverge_sdk::civilization::endpoints::postgres::compartments::Kind as Of;
use super::in_use;

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; `InUse` while some agent was made from it; else the
/// template deleted — its compartment of the database dropped with its
/// every table, its row kept, so one made anew is this one again, with a
/// fresh compartment. Its image's compartment stays: that goes by a
/// delete of its own. The tool templates it listed are listed by it no
/// more.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    let mut tx = civilization.store.begin().await?;
    let Some(record) = agents_templates::by_id(&mut tx, &frame.id, true).await? else {
        return Ok(Frame::NotFound);
    };
    let held = store::in_use::agents_templates(&mut tx).await?;
    let used = in_use(&held, &record);
    if used {
        return Ok(Frame::InUse);
    }
    database::remove(civilization, &mut tx, &database::template_of(Of::Agent, &record.id)).await?;
    // What it named its authorizer is let go with it.
    let named = named::set(&mut tx, Namer::AgentTemplate(&record.id), None).await?;
    agents_templates::delete(&mut tx, &record.id).await?;
    tx.commit().await?;
    authorizers::settle(civilization, &named).await;
    // The compartments' databases and roles go once their records
    // have. A drop that fails stays to be dropped, and the next one,
    // or the next start, finishes it: the delete is done either way.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    civilization.live.changed(Kind::AgentsTemplates);
    civilization.live.changed(Kind::ToolsTemplates);
    civilization.live.changed(Kind::PostgresCompartments);
    Ok(Frame::Deleted)
}
