//! Deleting an agent.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::delete::client::request;
use diverge_sdk::civilization::endpoints::agents::delete::server::response::Frame;
use diverge_sdk::civilization::endpoints::postgres::compartments::Kind as Of;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Failure, state};
use crate::authorizers;
use crate::containers;
use crate::civilization::{Civilization, Kind};
use crate::logs;
use crate::serve::reply;
use crate::database;
use crate::store::tools::named::{self, Namer};
use crate::store::{agents, tools, tools_templates};

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `NotFound`; `Active` while it is active,
/// or while any tool that would go with it is, a call or
/// a read that tool was asked still unanswered; `InUse` while an account
/// or a template that stays names any tool that would go its authorizer:
/// see [`going`](authorizers::going); else the agent gone — its container stopped if it was up,
/// its own compartment of the database
/// dropped with its every table, the tools it owns gone
/// with theirs, and the tool templates that named those and were the
/// agent's alone, with theirs, each
/// tool's run stopped, every other tool it had kept, and told,
/// its name free, its MCP session in every tool running forgotten,
/// every watch on its log ended and the log removed.
/// Its template's compartment and its image's stay: they are every
/// agent's of the template, and of the image. A compartment no
/// connection ever named was never made, and is nothing to drop.
///
/// Every record goes in one transaction, or none does. What follows the
/// commit is of what runs, and of what no record names any more: a
/// civilization that stops there finds the compartments still to be
/// dropped, and the logs that are nobody's, as it starts, and finishes.
async fn serve(frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, Failure> {
    // The agent is read first for the tools it has, whose templates
    // are locked before any row is: the one order every making and
    // removing of a tool keeps. An edit may give the agent a tool of
    // one more template between that reading and the agent's row
    // being locked, after which none can — a hold is a row that names
    // the agent's — so the templates are read again under the row's
    // lock, and a delete that finds one it did not lock lets
    // everything go and begins again.
    let (mut tx, agent) = loop {
        let mut tx = civilization.store.begin().await?;
        let Some(agent) = agents::by_reference(&mut tx, &frame.agent, false).await? else {
            return Ok(Frame::NotFound);
        };
        let templates = tools::templates_of_agent(&mut tx, agent.id).await?;
        tools::lock_all(&mut tx, &templates).await?;
        let Some(agent) = agents::by_reference(&mut tx, &frame.agent, true).await? else {
            return Ok(Frame::NotFound);
        };
        let now = tools::templates_of_agent(&mut tx, agent.id).await?;
        if now.iter().all(|template| templates.contains(template)) {
            break (tx, agent);
        }
    };
    let state = state(civilization, agent.id).await;
    if state.active {
        return Ok(Frame::Active);
    }
    // What goes with it, and nothing that something staying names.
    let going = match authorizers::going(&mut tx, agent.id).await? {
        Ok(going) => going,
        Err(named) => return Ok(Frame::InUse(named)),
    };
    // One that is working is not taken out from under its ask.
    for tool in &going.tools {
        if civilization.live.is_busy(tool.id).await {
            return Ok(Frame::Active);
        }
    }
    let had: Vec<containers::ToolKey> = tools::holds::of_agent(&mut tx, agent.id).await?.into_iter().map(|hold| hold.tool).collect();
    // The rows first, and nothing live touched: what the templates that
    // go name let go of, since a tool named is not removed; the tools
    // gone, each with its compartment; those templates gone with theirs;
    // and every other tool it had let go.
    for template in &going.templates {
        named::set(&mut tx, Namer::ToolTemplate(template), None).await?;
    }
    for tool in &going.tools {
        containers::remove(civilization, &mut tx, tool, Some(&agent)).await?;
    }
    for template in &going.templates {
        database::remove(civilization, &mut tx, &database::template_of(Of::Tool, template)).await?;
        tools_templates::delete(&mut tx, template).await?;
    }
    let removed: Vec<containers::ToolKey> = going.tools.iter().map(|tool| tool.id).collect();
    tools::holds::release_agent(&mut tx, agent.id).await?;
    database::remove(civilization, &mut tx, &database::instance_of_agent(&agent)).await?;
    agents::delete(&mut tx, agent.id).await?;
    tx.commit().await?;
    // Kept no more before it is stopped, or its supervisor would start
    // it again.
    containers::eager::unkeep_agent(civilization, agent.id).await;
    containers::stop_agent(civilization, agent.id).await;
    // What went is retired, its compartment dropped and its log
    // forgotten; what is left is told to read who has it anew, which
    // leaves an eager tool to its idle clock where the agent was the
    // last to have it.
    let left: Vec<containers::ToolKey> = had.into_iter().filter(|key| !removed.contains(key)).collect();
    containers::gone(civilization, removed).await;
    // The agent's own compartment, where no tool's went with it.
    let _ = database::drop_pending(&civilization.store, &civilization.database).await;
    for key in &left {
        containers::eager::held(civilization, *key, diverge_sdk::civilization::lifecycle::Cause::Attachment).await;
    }
    containers::tool_log::forget_agent(civilization, agent.key()).await;
    civilization.live.end_log(&civilization.logs, agent.id).await;
    // The agent is gone whether or not its log can be removed now: the
    // next start removes one that is nobody's.
    let _ = logs::remove(&civilization.store, agent.id).await;
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    if !going.templates.is_empty() {
        civilization.live.changed(Kind::ToolsTemplates);
    }
    civilization.live.changed(Kind::PostgresCompartments);
    // A tool the agent alone had is had no more, and what it exposed
    // is wanted no more.
    crate::exposures::sync(civilization, Some(&left)).await;
    Ok(Frame::Deleted)
}
