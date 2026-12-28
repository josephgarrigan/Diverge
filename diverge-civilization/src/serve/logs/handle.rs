//! The `logs` endpoint: whose log, judged, then sent.

use diverge_sdk::civilization::endpoints::logs::client::channel_request;
use diverge_sdk::civilization::endpoints::logs::client::request::{self, Subject};
use diverge_sdk::civilization::endpoints::logs::server::response::{Entry, Frame};
use diverge_sdk::civilization::grant;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Failure, Span, send};
use crate::commands::Commander;
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::logs::Filter;
use crate::serve::{agents, reply, tools};
use crate::store;

/// Send what the filter yields, watch if asked, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, who, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Judge the subject by its own family's `logs` grant and send its log.
///
/// The rules:
///
/// 1. No standing, no `logs` grant over the subject's family at all, or
///    a subject the grants do not reach, is `Forbidden`.
/// 2. A subject that is not there is the scope's error.
/// 3. Else the log is sent, and watched if asked, as
///    [`logs`](crate::serve::logs) states, each item wrapped in the
///    subject's kind; the scope is marked let through first, since a
///    watch's first answer may be long in coming.
async fn serve(scope: &ScopeHandle, frame: request::Frame, who: Who, civilization: &Civilization) -> Result<(), Failure> {
    let mut conn = civilization.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who).await? else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    let span = Span {
        from: frame.logs_index_from,
        to: frame.logs_index_to,
        last: frame.last,
        count: frame.count,
        watch: frame.watch,
    };
    let filter = Filter::of(&frame.types, frame.created_from, frame.created_to);
    match &frame.of {
        Subject::Agent(reference) => {
            if !judge::agents::holds(&standing, grant::agents::Over::Logs) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            let Some(agent) = store::agents::by_reference(&mut conn, reference, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the agent named is none the civilization has"))).await;
                return Ok(());
            };
            drop(conn);
            if !judge::agents::over(&standing, grant::agents::Over::Logs, &agent, agents::state(civilization, agent.id).await) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            scope.allowed().await;
            // Subscribe before the first read; the handle itself is let
            // go, so the agent's deletion — the sender gone — ends the
            // watch.
            let latest = civilization.live.log(&civilization.store, agent.id).await.latest.subscribe();
            send(scope, civilization, agent.id, latest, &span, &filter, |item| Frame::Item(Entry::Agent(item)), Frame::Watch, is_cancel).await?;
        }
        Subject::Tool(reference) => {
            if !judge::tools::holds(&standing, grant::tools::Over::Logs) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            let Some((tool, _)) = tools::resolve(&mut conn, civilization, reference, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the tool named is none the civilization has"))).await;
                return Ok(());
            };
            let Some(loaded) = tools::load(&mut conn, civilization, &tool).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the tool named is none the civilization has"))).await;
                return Ok(());
            };
            if !judge::tools::over(&standing, grant::tools::Over::Logs, &loaded.facts(&tool)) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            let key = tool.id;
            drop(conn);
            scope.allowed().await;
            let latest = civilization.live.tool_log(&civilization.store, key).await.latest.subscribe();
            send(scope, civilization, key, latest, &span, &filter, |item| Frame::Item(Entry::Tool(item)), Frame::Watch, is_cancel).await?;
        }
        Subject::Account(identity) => {
            if !judge::accounts::holds(&standing, grant::accounts::Over::Logs) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            let Some(account) = store::accounts::by_identity(&mut conn, identity, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the account named is none the civilization has"))).await;
                return Ok(());
            };
            drop(conn);
            let connected = civilization.live.is_connected(account.id).await;
            if !judge::accounts::over(&standing, grant::accounts::Over::Logs, &account, connected) {
                reply::reply(scope, &Frame::Forbidden).await;
                return Ok(());
            }
            scope.allowed().await;
            // The handle let go at once, so the account's deletion ends
            // the watch; the entry let go once the watch is over.
            let commander = Commander::Account(account.id);
            let latest = civilization.live.command_log(commander).await.latest.subscribe();
            let sent = send(scope, civilization, account.id, latest, &span, &filter, |item| Frame::Item(Entry::Account(item)), Frame::Watch, is_cancel).await;
            civilization.live.release_command_log(commander).await;
            sent?;
        }
    }
    Ok(())
}

/// Whether a channel request's payload is the cancel.
fn is_cancel(payload: &[u8]) -> bool {
    matches!(channel_request::Frame::decode(payload), Ok(channel_request::Frame::Cancel))
}
