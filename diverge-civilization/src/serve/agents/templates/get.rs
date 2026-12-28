//! Getting one agent template.

use diverge_sdk::civilization::grant::agents_templates::Over;
use diverge_sdk::civilization::endpoints::agents::templates::get::client::request;
use diverge_sdk::civilization::endpoints::agents::templates::get::server::response::Frame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents_templates};
use super::in_use;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all; `NotFound`; `Forbidden` for
/// a template the grants do not reach; `Forbidden` for a request whose
/// `arguments` is `true` and a template no `arguments` grant reaches;
/// else the template as a list reports it, its arguments with it
/// exactly when the request's `arguments` is `true`.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::agents_templates::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = agents_templates::by_id(&mut conn, &frame.id, false).await? else {
        return Ok(Frame::NotFound);
    };
    let held = store::in_use::agents_templates(&mut conn).await?;
    if !judge::agents_templates::over(&standing, Over::Get, &record, in_use(&held, &record)) {
        return Ok(Frame::Forbidden);
    }
    if frame.arguments && !judge::agents_templates::over(&standing, Over::Arguments, &record, in_use(&held, &record)) {
        return Ok(Frame::Forbidden);
    }
    Ok(Frame::Found(record.report(frame.arguments)))
}
