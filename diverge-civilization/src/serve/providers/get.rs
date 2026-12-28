//! Getting one provider.

use diverge_sdk::civilization::endpoints::providers::get::client::request;
use diverge_sdk::civilization::endpoints::providers::get::server::response::Frame;
use diverge_sdk::civilization::endpoints::providers::list::server::response::Provider;
use diverge_sdk::civilization::grant::providers::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store;

/// Answer the get and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `get` grant at all; `NotFound` for an identity no
/// record has; `Forbidden` for a record the grants do not reach; else
/// the provider as a list reports it.
async fn serve(frame: request::Frame, who: Who, civilization: &Civilization) -> Result<Frame, store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        return Ok(Frame::Forbidden);
    };
    if !judge::providers::holds(&standing, Over::Get) {
        return Ok(Frame::Forbidden);
    }
    let Some(record) = civilization.providers.record(&frame.identity) else {
        return Ok(Frame::NotFound);
    };
    if !judge::providers::over(&standing, Over::Get, &record) {
        return Ok(Frame::Forbidden);
    }
    Ok(Frame::Found(report(civilization, &record).await))
}

/// The provider of `record` as a get and a list report it: the record,
/// where the civilization stands with it now, and its latest capacity, while
/// it is connected.
pub async fn report(civilization: &Civilization, record: &store::providers::Record) -> Provider {
    let status = civilization.live.provider_status(&record.identity).await;
    let capacity = if status.connected() { civilization.live.capacity(&record.identity).map(|frame| (*frame).clone()) } else { None };
    Provider {
        identity: record.identity.clone(),
        direction: record.direction.clone(),
        enabled: record.enabled,
        description: record.description.clone(),
        tags: record.tags.clone(),
        created: record.created,
        creator: record.creator.clone(),
        status,
        capacity,
    }
}
