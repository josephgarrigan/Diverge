//! Attaching a tool to an agent.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::attach::client::request;
use diverge_sdk::civilization::endpoints::agents::attach::server::response::Frame;
use diverge_sdk::civilization::grant::tools_templates::Attach;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::state;
use crate::civilization::{Civilization, Kind};
use crate::containers::deploy;
use crate::containers::mcp::Kind as Served;
use crate::containers::{self, Key, Starting, ToolKey, eager, images};
use crate::judge::tools_templates::Attached;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::agents::Agent;
use crate::store::{self, agents, tools, tools_templates};

/// Answer the attach and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// Give the agent the tool of the template. The rules:
///
/// 1. `Forbidden` with no `attach` grant over tool templates at all;
///    `NotFound` for an agent that is none.
/// 2. **One change of its tools at a time.** The agent's start lock is
///    taken, and held to the end: an attach, a detach and a start of
///    one agent are made one after the other, so that a start reads the
///    agent's tools as a change left them, and a change finds the run a
///    start left.
/// 3. **Judged by one grant.** `TemplateNotFound` for a template that
///    is not on record; and the caller holds `attach` over the template
///    and the agent together, else `Forbidden`: see
///    [`attach`](judge::tools_templates::attach). A tool the agent's
///    record lists already is `Attached`, nothing done.
/// 4. **Held to what a declaration is held to**: see
///    [`holds`](deploy::holds).
/// 5. **The tool found, or made, and listed**, under the template's
///    lock: whose it is, is its image's scope's to say — this agent's,
///    or nobody's in particular.
/// 6. **Exposed.** What the tool exposes is opened as its template
///    says, and one that is not open is the error.
/// 7. **Deployed before it is served**, on an agent whose container is
///    up: the agent holds the tool as it holds every tool it is
///    served, the tool's run is found or started and waited for — and
///    then the agent is served it, named by its server, which tells the
///    agent its tool list changed. On an agent whose container is down
///    nothing is deployed: its next start deploys what it lists.
/// 8. **All of it, or none.** An attach that fails after the tool was
///    listed is undone: listed no more, and the tool removed where
///    nothing else has it.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let (standing, id) = {
        let mut conn = civilization.store.acquire().await?;
        let Some(standing) = Standing::of(&mut conn, who).await? else {
            return Ok(Frame::Forbidden);
        };
        if !judge::tools_templates::holds_attach(&standing, Attach::Attach) {
            return Ok(Frame::Forbidden);
        }
        let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        (standing, agent.id)
    };
    // Rule 2.
    let _starting = Starting::hold(civilization, Key::Agent(id)).await;
    let run = civilization.live.agent_run(id).await;
    let state = state(civilization, id).await;
    let template = frame.template.as_str();
    let (agent, record) = {
        let mut conn = civilization.store.acquire().await?;
        let Some(agent) = agents::by_id(&mut conn, id, false).await? else {
            return Ok(Frame::NotFound);
        };
        // Rule 3.
        let Some(record) = tools_templates::by_id(&mut conn, template, false).await? else {
            return Ok(Frame::TemplateNotFound);
        };
        let in_use = store::in_use::tools_templates(&mut conn).await?.contains(template);
        if !judge::tools_templates::attach(&standing, Attach::Attach, Attached::Here { record: &record, in_use }, &agent, state) {
            return Ok(Frame::Forbidden);
        }
        (agent, record)
    };
    if agent.tools.contains_key(template) {
        return Ok(Frame::Attached);
    }
    // Rules 4 and 5.
    let (tool, kind) = match list(civilization, &standing, &agent, &record).await? {
        Ok(listed) => listed,
        Err(answer) => return Ok(answer),
    };
    // Rule 6.
    crate::exposures::sync(civilization).await;
    if let Err(why) = civilization.exposures.green(tool).await {
        undo(civilization, &agent, template, tool).await;
        return Ok(Frame::Error(reply::failure(&why)));
    }
    if kind == Served::Eager {
        eager::held(civilization, tool, Cause::Attachment).await;
    }
    // Rule 7.
    if let Some(run) = &run {
        containers::hold(civilization, run, tool).await;
        let deployed = containers::use_tool(civilization, tool, Cause::Attachment).await;
        let served = match deployed {
            Ok(_) => civilization.live.tool_run(tool).await.ok_or_else(|| "the tool's run ended as it started".to_string()),
            Err(error) => Err(error.to_string()),
        };
        match served {
            Ok(served) => containers::listed(run, tool, template, kind, &served).await,
            Err(why) => {
                // Rule 8.
                containers::unhold(civilization, run, tool).await;
                undo(civilization, &agent, template, tool).await;
                return Ok(Frame::Error(reply::failure(&why)));
            }
        }
    }
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Attached)
}

/// Rules 4 and 5 of [`serve`]: the tool listed, and what it is; else
/// the answer.
async fn list(civilization: &Arc<Civilization>, standing: &Standing, agent: &Agent, record: &tools_templates::Record) -> Result<Result<(ToolKey, Served), Frame>, store::Error> {
    // Rule 4.
    let document = match images::document(civilization, &record.template.image).await? {
        Ok(document) => document,
        Err(why) => return Ok(Err(Frame::Error(reply::failure(&why)))),
    };
    let document = match deploy::holds(&record.template, document) {
        Ok(document) => document,
        Err(why) => return Ok(Err(Frame::Error(reply::failure(&why)))),
    };
    // Rule 5.
    let template = record.id.as_str();
    let mut tx = civilization.store.begin().await?;
    tools::lock(&mut tx, template).await?;
    if tools_templates::by_id(&mut tx, template, false).await?.is_none() {
        return Ok(Err(Frame::TemplateNotFound));
    }
    let tool = tools::find_or_create(
        &mut tx,
        &tools::Had {
            template,
            scope: document.scope,
            agent: agent.id,
            creator: &standing.creator,
        },
    )
    .await?;
    tools::holds::list(&mut tx, tool.id, agent.id).await?;
    if let Some(why) = crate::exposures::conflicts(&mut tx, &[tool.id]).await? {
        return Ok(Err(Frame::Error(reply::failure(&why))));
    }
    tx.commit().await?;
    Ok(Ok((tool.id, Served::of(&tool))))
}

/// Rule 8 of [`serve`]: the tool listed no more, and removed where
/// nothing else has it. A store that cannot be written leaves the
/// listing, which the agent's next start deploys or fails on.
async fn undo(civilization: &Arc<Civilization>, agent: &Agent, template: &str, tool: ToolKey) {
    let undone = async {
        let mut tx = civilization.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        tools::holds::unlist(&mut tx, tool, agent.id).await?;
        let reaped = containers::reap(civilization, &mut tx, std::slice::from_ref(&template.to_string())).await?;
        tx.commit().await?;
        Ok::<_, store::Error>(reaped)
    }
    .await;
    let Ok(reaped) = undone else {
        return;
    };
    let gone = reaped.contains(&tool);
    containers::gone(civilization, reaped).await;
    if !gone {
        eager::held(civilization, tool, Cause::Attachment).await;
        crate::exposures::sync(civilization).await;
    }
}
