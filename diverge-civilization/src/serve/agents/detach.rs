//! Detaching tools from an agent, all of them or none.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::detach::client::request;
use diverge_sdk::civilization::endpoints::agents::detach::server::response::Frame;
use diverge_sdk::civilization::grant::tools_templates::Attach;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::state;
use crate::civilization::{Civilization, Kind};
use crate::containers::{self, Key, Starting, ToolKey, eager, tool_log};
use crate::judge::tools_templates::Attached;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents, tools, tools_templates};

/// Answer the detach and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// Take the tools of the templates from the agent. The rules:
///
/// 1. `Forbidden` with no `detach` grant over tool templates at all;
///    `NotFound` for an agent that is none; the error where no template
///    is named.
/// 2. **One change of its tools at a time**: the agent's start lock,
///    taken and held to the end, as an [`attach`](super::attach)
///    takes it.
/// 3. **Every one judged first.** The caller holds, for each template,
///    `detach` over it and the agent together, else the whole is
///    `Forbidden`: see [`attach`](judge::tools_templates::attach). A
///    template that is on record no more is judged by its id alone.
///    One the agent's record does not list is taken already; where it
///    lists none of them, the answer is `Detached`, nothing done.
/// 4. **Not while the agent is in any of them.** Where a running agent
///    has a call or a read unanswered in one, the answer is `Active`,
///    naming each such, and nothing was held back. Otherwise, from the
///    same instant until the taking is made or not, a call or a read of
///    the agent's in any of them waits: see
///    [`leave`](crate::containers::mcp::Served::leave).
/// 5. **One transaction.** Under every template's lock each listing is
///    cleared, and each tool nothing has any more removed: see
///    [`reap`](containers::reap). It is made whole or not at all.
/// 6. **Served no more, at one instant.** A running agent is served
///    none of them from then, told its tool list changed, lets its hold
///    on each go, and its session in each is closed. One whose program
///    declares a tool is served that one as before.
/// 7. **A taking that is not made changes nothing**: the agent is
///    served what it was, and the calls that waited go on.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let (standing, id) = {
        let mut conn = civilization.store.acquire().await?;
        let Some(standing) = Standing::of(&mut conn, who).await? else {
            return Ok(Frame::Forbidden);
        };
        if !judge::tools_templates::holds_attach(&standing, Attach::Detach) {
            return Ok(Frame::Forbidden);
        }
        let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        (standing, agent.id)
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
    let state = state(civilization, id).await;
    // Rule 3.
    let mut taken: Vec<(String, ToolKey)> = Vec::with_capacity(templates.len());
    {
        let mut conn = civilization.store.acquire().await?;
        let Some(agent) = agents::by_id(&mut conn, id, false).await? else {
            return Ok(Frame::NotFound);
        };
        let used = store::in_use::tools_templates(&mut conn).await?;
        for template in templates {
            let record = tools_templates::by_id(&mut conn, &template, false).await?;
            let judged = match &record {
                Some(record) => Attached::Here { record, in_use: used.contains(&template) },
                None => Attached::Gone(&template),
            };
            if !judge::tools_templates::attach(&standing, Attach::Detach, judged, &agent, state) {
                return Ok(Frame::Forbidden);
            }
            if let Some(tool) = tools::listed(&mut conn, id, &template).await? {
                taken.push((template, tool));
            }
        }
    }
    if taken.is_empty() {
        return Ok(Frame::Detached);
    }
    let keys: Vec<ToolKey> = taken.iter().map(|(_, tool)| *tool).collect();
    let templates: Vec<String> = taken.iter().map(|(template, _)| template.clone()).collect();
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
    let reaped = {
        let mut tx = civilization.store.begin().await?;
        tools::lock_all(&mut tx, &templates).await?;
        for tool in &keys {
            tools::holds::unlist(&mut tx, *tool, id).await?;
        }
        let reaped = containers::reap(civilization, &mut tx, &templates).await?;
        tx.commit().await?;
        reaped
    };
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
    let kept: Vec<ToolKey> = keys.into_iter().filter(|tool| !reaped.contains(tool)).collect();
    containers::gone(civilization, reaped).await;
    if !kept.is_empty() {
        for tool in kept {
            eager::held(civilization, tool, Cause::Attachment).await;
        }
        crate::exposures::sync(civilization).await;
    }
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Detached)
}
