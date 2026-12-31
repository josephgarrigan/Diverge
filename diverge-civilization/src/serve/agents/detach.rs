//! Detaching tools from an agent, all of them or none.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::detach::client::request;
use diverge_sdk::civilization::endpoints::agents::detach::server::response::Frame;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::containers::{self, Key, Starting, ToolKey, eager, tool_log};
use crate::serve::reply;
use crate::store::{self, agents, tools};

/// Answer the detach and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// Take the tools of the templates from the agent. The rules:
///
/// 1. `NotFound` for an agent that is none; the error where no template
///    is named.
/// 2. **One change of its tools at a time**: the agent's start lock,
///    taken and held to the end, as an [`attach`](super::attach)
///    takes it.
/// 3. **Only what is attached.** Where the agent's own template lists any
///    of them the answer is `InTemplate`, naming each such, and nothing is
///    done: the agent has those for as long as it is. One the agent has
///    not is taken already; where it has none of them, the answer is
///    `Detached`, nothing done.
/// 4. **Not while the agent is in any of them.** Where a running agent
///    has a call or a read unanswered in one, the answer is `Active`,
///    naming each such, and nothing was held back. Otherwise, from the
///    same instant until the taking is made or not, a call or a read of
///    the agent's in any of them waits: see
///    [`leave`](crate::containers::mcp::Served::leave).
/// 5. **One transaction.** Each is the agent's no more: made whole or not
///    at all. Every tool is kept, whether anything has it still or not:
///    attached again, it is the same tool.
/// 6. **Served no more, at one instant.** A running agent is served
///    none of them from then, told its tool list changed, lets its hold
///    on each go, and its session in each is closed.
/// 7. **A taking that is not made changes nothing**: the agent is
///    served what it was, and the calls that waited go on.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let id = {
        let mut conn = civilization.store.acquire().await?;
        let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        agent.id
    };
    let mut templates = frame.templates;
    templates.sort();
    templates.dedup();
    if templates.is_empty() {
        return Ok(Frame::Error(reply::failure(&"no tool template is named")));
    }
    // Rule 2.
    let _starting = Starting::hold(civilization, Key::Agent(id)).await;
    let run = civilization.live.agent_run(id).await;
    // Rule 3.
    let mut taken: Vec<(String, ToolKey)> = Vec::with_capacity(templates.len());
    {
        let mut conn = civilization.store.acquire().await?;
        let Some(agent) = agents::by_id(&mut conn, id, false).await? else {
            return Ok(Frame::NotFound);
        };
        let given: Vec<String> = templates.iter().filter(|template| agent.given.contains(template)).cloned().collect();
        if !given.is_empty() {
            return Ok(Frame::InTemplate { templates: given });
        }
        for template in templates {
            if let Some(tool) = tools::had(&mut conn, id, &template).await? {
                taken.push((template, tool));
            }
        }
    }
    if taken.is_empty() {
        return Ok(Frame::Detached);
    }
    let keys: Vec<ToolKey> = taken.iter().map(|(_, tool)| *tool).collect();
    // Rule 4. Dropped however this ends, which is what lets the calls
    // that wait go on: after rule 6 where the taking was made, and as
    // things were where it was not.
    let leaving = match &run {
        Some(run) => match run.served.lock().await.leave(&keys) {
            Ok(leaving) => Some(leaving),
            Err(using) => {
                let templates = taken.into_iter().filter(|(_, tool)| using.contains(tool)).map(|(template, _)| template).collect();
                return Ok(Frame::Active { templates });
            }
        },
        None => None,
    };
    // Rule 5; a failure is rule 7.
    {
        let mut tx = civilization.store.begin().await?;
        for tool in &keys {
            tools::holds::remove(&mut tx, *tool, id).await?;
        }
        tx.commit().await?;
    }
    // Rule 6.
    if let Some(run) = &run {
        let left = containers::unlisted(civilization, run, &keys).await;
        drop(leaving);
        for tool in left {
            if let Some(served) = civilization.live.tool_run(tool).await {
                tool_log::close_session(&served, &run.stamp.attestation());
                tool_log::end_session(&served, &run.stamp.attestation()).await;
            }
        }
    }
    for tool in &keys {
        eager::held(civilization, *tool, Cause::Attachment).await;
    }
    crate::exposures::sync(civilization, Some(&keys)).await;
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Detached)
}
