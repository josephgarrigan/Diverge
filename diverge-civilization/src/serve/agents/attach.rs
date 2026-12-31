//! Attaching a tool to an agent.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::attach::client::request;
use diverge_sdk::civilization::endpoints::agents::attach::server::response::Frame;
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::civilization::{Civilization, Kind};
use crate::containers::deploy;
use crate::containers::mcp::Kind as Served;
use crate::containers::{self, Key, Starting, ToolKey, eager, images};
use crate::judge::Who;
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
/// 1. `NotFound` for an agent that is none.
/// 2. **One change of its tools at a time.** The agent's start lock is
///    taken, and held to the end: an attach, a detach and a start of
///    one agent are made one after the other, so that a start reads the
///    agent's tools as a change left them, and a change finds the run a
///    start left.
/// 3. `TemplateNotFound` for a template that is not on record;
///    `InTemplate` for one the agent's own template lists, whose tool the
///    agent has for as long as it is. A tool attached already is
///    `Attached`, nothing done.
/// 4. **Its image is a tool's**, by its document.
/// 5. **The tool found, or made, and listed**, under the template's
///    lock: whose it is, is its image's scope's to say — this agent's,
///    or nobody's in particular. One that is not there is made only if
///    it may be: see [`made`](deploy::made).
/// 6. **Exposed.** What the tool exposes is opened as its template
///    says, and one that is not open is the error.
/// 7. **Deployed before it is served**, on an agent whose container is
///    up: the agent holds the tool as it holds every tool it is
///    served, the tool's run is found or started and waited for — and
///    then the agent is served it, named by its server, which tells the
///    agent its tool list changed. On an agent whose container is down
///    nothing is deployed: its next start deploys what it lists.
/// 8. **All of it, or none.** An attach that fails after the tool was
///    listed is undone: listed no more, and the tool removed where this
///    attach made it and nothing else has come to have it.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    let (creator, id) = {
        let mut conn = civilization.store.acquire().await?;
        let Some(creator) = who.creator(&mut conn).await? else {
            return Ok(Frame::Unauthorized);
        };
        let Some(agent) = agents::by_reference(&mut conn, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        (creator, agent.id)
    };
    // Rule 2.
    let _starting = Starting::hold(civilization, Key::Agent(id)).await;
    let run = civilization.live.agent_run(id).await;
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
        (agent, record)
    };
    if agent.given.iter().any(|given| given == template) {
        return Ok(Frame::InTemplate);
    }
    if agent.tools.contains_key(template) {
        return Ok(Frame::Attached);
    }
    // Rules 4 and 5.
    let (tool, kind, made) = match list(civilization, &creator, &agent, &record).await? {
        Ok(listed) => listed,
        Err(answer) => return Ok(answer),
    };
    // Rule 6.
    crate::exposures::sync(civilization, Some(&[tool])).await;
    if let Err(why) = civilization.exposures.green(tool).await {
        undo(civilization, &agent, template, tool, made).await;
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
                undo(civilization, &agent, template, tool, made).await;
                return Ok(Frame::Error(reply::failure(&why)));
            }
        }
    }
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    Ok(Frame::Attached)
}

/// Rules 4 and 5 of [`serve`]: the tool listed, what it is, and whether
/// it was made for this; else the answer.
async fn list(civilization: &Arc<Civilization>, creator: &Creator, agent: &Agent, record: &tools_templates::Record) -> Result<Result<(ToolKey, Served, bool), Frame>, store::Error> {
    // Rule 4.
    let document = match images::document(civilization, &record.template.image).await? {
        Ok(document) => document,
        Err(why) => return Ok(Err(Frame::Error(reply::failure(&why)))),
    };
    let document = match deploy::of_tool(document) {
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
    // Its row held to the end, so that no delete of it comes between.
    if agents::by_id(&mut tx, agent.id, true).await?.is_none() {
        return Ok(Err(Frame::NotFound));
    }
    let (tool, made) = match deploy::made(&mut tx, template, &record.template, &document, Some(agent.id), creator).await? {
        Ok(made) => made,
        Err(why) => return Ok(Err(Frame::Error(reply::failure(&why)))),
    };
    tools::holds::add(&mut tx, tool.id, agent.id).await?;
    tx.commit().await?;
    Ok(Ok((tool.id, Served::of(&tool), made)))
}

/// Rule 8 of [`serve`]: the tool listed no more, and removed where the
/// attach `made` it and nothing else has it or names it. A store that cannot be
/// written leaves the listing, which the agent's next start deploys or
/// fails on.
async fn undo(civilization: &Arc<Civilization>, agent: &Agent, template: &str, tool: ToolKey, made: bool) {
    let undone = async {
        let mut tx = civilization.store.begin().await?;
        tools::lock(&mut tx, template).await?;
        tools::holds::remove(&mut tx, tool, agent.id).await?;
        let mut removed = false;
        if made && !tools::holds::held(&mut tx, tool).await? && !tools::named::is(&mut tx, tool).await? {
            if let Some(record) = tools::by_id(&mut tx, tool, true).await? {
                containers::remove(civilization, &mut tx, &record, Some(agent)).await?;
                removed = true;
            }
        }
        tx.commit().await?;
        Ok::<_, store::Error>(removed)
    }
    .await;
    let Ok(removed) = undone else {
        return;
    };
    if removed {
        containers::gone(civilization, vec![tool]).await;
    } else {
        eager::held(civilization, tool, Cause::Attachment).await;
        crate::exposures::sync(civilization, Some(&[tool])).await;
    }
}
