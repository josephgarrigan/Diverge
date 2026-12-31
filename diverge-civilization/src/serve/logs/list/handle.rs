//! The `logs list` endpoint: whose log, then sent.

use diverge_sdk::civilization::endpoints::logs::list::client::channel_request;
use diverge_sdk::civilization::endpoints::logs::list::client::request;
use diverge_sdk::civilization::endpoints::logs::list::server::response::Frame;
use diverge_sdk::civilization::endpoints::logs::{Entry, Subject};
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Span, send};
use crate::serve::logs::Failure;
use crate::civilization::Civilization;
use crate::logs::Filter;
use crate::serve::{reply, tools};
use crate::store;

/// Send what the filter yields, watch if asked, and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Civilization) {
    if let Err(error) = serve(&scope, frame, civilization).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// Find the subject and send its log.
///
/// The rules:
///
/// 1. A subject that is not there is the scope's error.
/// 2. Else the log is sent, and watched if asked, as
///    [`list`](crate::serve::logs::list) states, each item wrapped in the
///    subject's kind.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Civilization) -> Result<(), Failure> {
    let mut conn = civilization.store.acquire().await?;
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
            let Some(agent) = store::agents::by_reference(&mut conn, reference, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the agent named is none the civilization has"))).await;
                return Ok(());
            };
            drop(conn);
            // Subscribe before the first read; the handle itself is let
            // go, so the agent's deletion — the sender gone — ends the
            // watch.
            let latest = civilization.live.log(&civilization.logs, &civilization.store, agent.id).await.latest.subscribe();
            send(scope, civilization, agent.id, latest, &span, &filter, |item| Frame::Item(Entry::Agent(item)), Frame::Watch, is_cancel).await?;
        }
        Subject::Tool(reference) => {
            let Some((tool, _)) = tools::resolve(&mut conn, civilization, reference, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the tool named is none the civilization has"))).await;
                return Ok(());
            };
            let key = tool.id;
            drop(conn);
            let latest = civilization.live.tool_log(&civilization.logs, &civilization.store, key).await.latest.subscribe();
            send(scope, civilization, key, latest, &span, &filter, |item| Frame::Item(Entry::Tool(item)), Frame::Watch, is_cancel).await?;
        }
        Subject::Account(identity) => {
            let Some(account) = store::accounts::by_identity(&mut conn, identity, false).await? else {
                reply::reply(scope, &Frame::Error(reply::failure(&"the account named is none the civilization has"))).await;
                return Ok(());
            };
            drop(conn);
            // The handle let go at once, so the account's deletion ends
            // the watch; the entry let go once the watch is over.
            let latest = civilization.live.command_log(account.id).await.latest.subscribe();
            let sent = send(scope, civilization, account.id, latest, &span, &filter, |item| Frame::Item(Entry::Account(item)), Frame::Watch, is_cancel).await;
            civilization.live.release_command_log(account.id).await;
            sent?;
        }
    }
    Ok(())
}

/// Whether a channel request's payload is the cancel.
fn is_cancel(payload: &[u8]) -> bool {
    matches!(channel_request::Frame::decode(payload), Ok(channel_request::Frame::Cancel))
}
