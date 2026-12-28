//! Keeping one request in its requester's book.

use std::sync::Arc;

use diverge_sdk::civilization::agent_log;
use diverge_sdk::civilization::command_log::{self, Command};
use diverge_sdk::civilization::endpoints::ClientRequest;
use diverge_sdk::civilization::tool_log;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::wire::server::verdict::Verdict;

use super::{Commander, body};
use crate::containers::lifecycle;
use crate::containers::tool_log as tool_logs;
use crate::civilization::Civilization;
use crate::judge::Who;
use crate::logs;
use crate::store::AccountId;

/// Have the request kept when the civilization decides it.
///
/// The rules:
///
/// 1. A request the civilization could not read is not kept.
/// 2. The scope's [`Verdict`] decides `allowed`: the handler's word that
///    it let the request through, or a scope ended with no answer, is
///    `true`; a first answer is `false` exactly when it is the request's
///    own `Forbidden`, byte for byte.
/// 3. The command goes into the requester's book ([`Commander`]), kept
///    on a task of its own so the scope never waits on the log.
pub async fn record(scope: &ScopeHandle, request: &ClientRequest<'_>, payload: &[u8], who: &Who, civilization: &Arc<Civilization>) {
    // Rule 1.
    if let ClientRequest::Invalid(_) = request {
        return;
    }
    let commander = Commander::of(who);
    let path = request.path();
    let forbidden = request.forbidden();
    let request = body(path, payload);
    let civilization = Arc::clone(civilization);
    scope
        .on_verdict(Box::new(move |verdict| {
            // Rule 2.
            let allowed = match verdict {
                Verdict::Allowed | Verdict::Nothing => true,
                Verdict::Response(bytes) => forbidden.as_deref() != Some(bytes),
            };
            let command = Command { path: path.to_string(), request, allowed };
            // Rule 3.
            tokio::spawn(async move { keep(&civilization, commander, command).await });
        }))
        .await;
}

/// The command into its book, under the book's live lock, which is let
/// go after, as rule 2 of [`command_log`](crate::civilization::Live::command_log)
/// states. A container's goes into its own log, a tool's or an
/// agent's, as any item that moves nothing in the run's life does. A
/// log that cannot be written fails nothing it records.
async fn keep(civilization: &Civilization, commander: Commander, command: Command) {
    match commander {
        Commander::Account(id) => {
            {
                let log = civilization.live.command_log(commander).await;
                let _held = log.lock.lock().await;
                if let Ok(index) = append(civilization, id, command_log::Item::Command(command)).await {
                    log.latest.send_replace(index);
                }
            }
            civilization.live.release_command_log(commander).await;
        }
        Commander::Tool(key) => tool_logs::note(civilization, key, tool_log::Item::Command(command)).await,
        Commander::Agent(id) => {
            let log = civilization.live.log(&civilization.store, id).await;
            let item = agent_log::Item::Command(agent_log::Command { r#type: Default::default(), command });
            let _ = lifecycle::note(civilization.store.clone(), id, log, item).await;
        }
    }
}

/// One item appended to the account's command log: its `logs_index`.
async fn append(civilization: &Civilization, account: AccountId, item: command_log::Item) -> Result<u64, logs::Error> {
    let mut conn = civilization.store.logs().await?;
    logs::append(&mut conn, account, item).await
}
