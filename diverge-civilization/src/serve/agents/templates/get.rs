//! Getting one agent template.

use diverge_sdk::civilization::endpoints::agents::templates::get::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store::{self, agents_templates};

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; else the template as a list reports it, its arguments with
/// it exactly when the request's `arguments` is `true`.
async fn serve(frame: request::Frame, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(record) = agents_templates::by_id(&mut conn, &frame.id, false).await? else {
        return Ok(Frame::NotFound);
    };
    Ok(Frame::Found(record.report(frame.arguments)))
}
