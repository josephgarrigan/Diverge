//! Making a request of others, and waiting for its answer.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::requests::RequestId;
use diverge_sdk::civilization::endpoints::requests::create::client::request::{self, To};
use diverge_sdk::civilization::endpoints::requests::create::client::channel_request;
use diverge_sdk::civilization::endpoints::requests::create::server::response::{Created, Frame, Responded};
use diverge_sdk::civilization::grant;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use sqlx::PgConnection;

use super::eligible;
use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::requests::Party;
use crate::serve::reply;
use crate::store::{self, accounts, agents, tools};

/// Serve the create to its end, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// The rules:
///
/// 1. `Forbidden` with no `request` grant at all: over accounts, over
///    agents, or over tools.
/// 2. **Made of somebody**, by [`sendable`], before the request
///    exists: `NoRecipient` where no account, no agent and no tool there is is
///    both addressed and reached. Nothing else about whom it names
///    refuses it.
/// 3. **Created.** An id is drawn at random; the request is entered,
///    with the caller's grants as they are now, then its row is
///    inserted — rule 1 of [`Asking`](crate::requests::Asking) — and
///    `Created` is sent. Every party it is made of lists it from then
///    on.
/// 4. **Answered.** `Responded`, as the answer came back: the request
///    is over, its row taken already. A request whose `respondable`
///    is `false` is never answered: no answer takes its row, and it
///    ends by rule 5 alone.
/// 5. **Taken back.** The caller's `Cancel`, the caller gone, or the
///    caller reading no more ends the request with no `Responded`.
/// 6. **Either way, ended.** Its row is deleted, where an answer did
///    not take it, and it is left; every list is told.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<(), store::Error> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    // Rule 1.
    let holds = judge::accounts::holds(&standing, grant::accounts::Over::Request)
        || judge::agents::holds(&standing, grant::agents::Over::Request)
        || judge::tools::holds(&standing, grant::tools::Over::Request);
    if !holds {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    // Rule 2.
    if !sendable(&mut conn, civilization, &standing, &frame.to).await? {
        reply::reply(scope, &Frame::NoRecipient).await;
        return Ok(());
    }
    scope.allowed().await;
    // Rule 3.
    let id = RequestId(uuid::Uuid::new_v4().to_string());
    let creator = standing.creator.clone();
    let mut answered = civilization.live.requests.enter(id.clone(), standing).await;
    let inserted = store::requests::insert(&mut conn, &id, &frame.request, frame.respondable, &frame.to, &creator).await;
    drop(conn);
    if let Err(error) = inserted {
        civilization.live.requests.leave(&id).await;
        return Err(error);
    }
    civilization.live.changed(Kind::Requests);
    reply::reply(scope, &Frame::Created(Created { id: id.clone() })).await;
    loop {
        tokio::select! {
            // Rule 4.
            answer = &mut answered => {
                if let Ok(answer) = answer {
                    reply::reply(scope, &Frame::Responded(Responded { response: answer.response, from: answer.from })).await;
                }
                break;
            }
            // Rule 5.
            request = scope.recv_channel_request() => {
                let Some(bytes) = request else {
                    break;
                };
                let Ok(ClientFrame::ChannelRequest { payload, .. }) = ClientFrame::decode(&bytes) else {
                    continue;
                };
                if let Ok(channel_request::Frame::Cancel) = channel_request::Frame::decode(payload) {
                    break;
                }
            }
            _ = scope.over() => break,
        }
    }
    // Nothing waits for an answer now: one sent after is not heard,
    // and its `respond` is told so.
    drop(answered);
    // Rule 6.
    let deleted = match civilization.store.acquire().await {
        Ok(mut conn) => store::requests::delete(&mut conn, &id).await,
        Err(error) => Err(error),
    };
    civilization.live.requests.leave(&id).await;
    civilization.live.changed(Kind::Requests);
    deleted
}

/// Rule 2 of [`serve`]: whether the request made `to` those is made
/// of anybody. The rules:
///
/// 1. **Anybody there is.** Every account, every agent and every tool is
///    asked of [`eligible`], which is the judgement a list is made
///    by: addressed by `to`, and reached by the `request` grant for
///    its kind. So a request passes here exactly where some party
///    would list it.
/// 2. **One is enough.** The first that passes answers, and the rest
///    are not read.
/// 3. **Listing is not asked.** Whether a party is connected, or lists
///    at all, changes nothing here.
/// 4. **Nothing is told of what did not pass.** A name that names
///    nothing, a party addressed and not reached, and a tag nobody
///    reached carries are one answer, and the caller is not told which.
async fn sendable(conn: &mut PgConnection, civilization: &Arc<Civilization>, standing: &Standing, to: &To) -> Result<bool, store::Error> {
    for account in accounts::all(conn).await? {
        if eligible(conn, civilization, &Party::Account(account.id), to, standing).await? {
            return Ok(true);
        }
    }
    for agent in agents::all(conn).await? {
        if eligible(conn, civilization, &Party::Agent(agent.id), to, standing).await? {
            return Ok(true);
        }
    }
    for tool in tools::all(conn).await? {
        if eligible(conn, civilization, &Party::Tool(tool.id), to, standing).await? {
            return Ok(true);
        }
    }
    Ok(false)
}
