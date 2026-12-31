//! Keeping one request in its requester's book.

use std::sync::Arc;

use diverge_sdk::civilization::agent_log;
use diverge_sdk::civilization::command_log::{self, Command};
use diverge_sdk::civilization::tool_log;

use super::{Commander, body};
use crate::authorizers::{Asked, Decision};
use crate::containers::lifecycle;
use crate::containers::tool_log as tool_logs;
use crate::civilization::Civilization;
use crate::judge::Who;
use crate::serve::reply;

/// Have the request kept, once its authorizer has been asked. The rules:
///
/// 1. **What came of asking is kept with it**: the authorizer, whether
///    it authorized the request, what it said with a refusal, and why it gave no answer where it gave
///    none, which its requester having left first is one of.
/// 2. **A request nothing was asked about is not kept**: its requester
///    is on record no more, or could not be read.
/// 3. **Its secrets are not**: see [`body`]. The authorizer was given
///    them.
/// 4. **Into the requester's book** ([`Commander`]), on a task of its
///    own, so that the request never waits on the log.
pub fn record(path: &str, payload: &[u8], who: &Who, asked: &Asked, civilization: &Arc<Civilization>) {
    // Rule 2.
    let Some(authorizer) = asked.authorizer.clone() else {
        return;
    };
    let command = Command {
        path: path.to_string(),
        // Rule 3.
        request: body(path, payload),
        // Rule 1.
        authorizer,
        authorized: asked.decision == Decision::Authorized,
        authorizer_error: match &asked.decision {
            Decision::Failed(error) => Some(error.clone()),
            Decision::Left => Some(reply::failure(&"the caller left before the authorizer answered")),
            Decision::Authorized | Decision::Unauthorized(_) => None,
        },
        authorizer_message: match &asked.decision {
            Decision::Unauthorized(message) => message.clone(),
            Decision::Authorized | Decision::Failed(_) | Decision::Left => None,
        },
    };
    // Rule 4.
    let (commander, civilization) = (Commander::of(who), Arc::clone(civilization));
    tokio::spawn(async move { keep(&civilization, commander, command).await });
}

/// The command into its book, through the book's live log, which is let
/// go after, as rule 2 of [`command_log`](crate::civilization::Live::command_log)
/// states. A container's goes into its own log, a tool's or an
/// agent's, as any item that moves nothing in the run's life does. A
/// log that cannot be written now fails nothing it records: the command
/// waits in it.
async fn keep(civilization: &Civilization, commander: Commander, command: Command) {
    match commander {
        Commander::Account(id) => {
            {
                let log = civilization.live.command_log(id).await;
                let mut held = log.hold().await;
                log.keep(&civilization.logs, &mut held, [command_log::Item::Command(command).into()]).await;
            }
            civilization.live.release_command_log(id).await;
        }
        Commander::Tool(key) => tool_logs::note(civilization, key, tool_log::Item::Command(command)).await,
        Commander::Agent(id) => {
            let log = civilization.live.log(&civilization.logs, &civilization.store, id).await;
            let item = agent_log::Item::Command(agent_log::Command { r#type: Default::default(), command });
            lifecycle::note(&civilization.logs, &log, item, None).await;
        }
    }
}
