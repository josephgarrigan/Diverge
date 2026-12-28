//! Deleting an agent.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::delete::client::request;
use diverge_sdk::civilization::endpoints::agents::delete::server::response::Frame;
use diverge_sdk::civilization::grant::agents::Over;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use super::{Failure, state};
use crate::containers;
use crate::civilization::{Civilization, Kind};
use crate::judge::{self, Standing, Who};
use crate::logs;
use crate::serve::reply;
use crate::database;
use crate::store::{agents, tools};

/// Answer the delete and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, civilization: &Arc<Civilization>) {
    let answer = match serve(frame, who, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `delete` grant at all; `NotFound`; `Forbidden`
/// for an agent the grants do not reach; `Active` while it is active,
/// or while any tool that would go with it is — one it
/// owns, or one nothing else has, see
/// [`reap`](containers::reap) — a call or
/// a read that tool was asked still unanswered; else the agent gone — its container stopped if it was up,
/// its own compartment of the database
/// dropped with its every table, the tools it owns gone
/// with theirs, and the tools it had
/// that nothing has any more gone too, each
/// one's run stopped, every other tool it had told,
/// its name free, its MCP session in every tool running forgotten,
/// every watch on its log ended and the log removed.
/// Its template's compartment and its image's stay: they are every
/// agent's of the template, and of the image. A compartment no
/// connection ever named was never made, and is nothing to drop.
async fn serve(frame: request::Frame, who: Who, civilization: &Arc<Civilization>) -> Result<Frame, Failure> {
    // The agent is read first for the tools it has, whose templates
    // are locked before any row is: the one order every making and
    // removing of a tool keeps. An edit may give the agent a tool of
    // one more template between that reading and the agent's row
    // being locked, after which none can — a hold is a row that names
    // the agent's — so the templates are read again under the row's
    // lock, and a delete that finds one it did not lock lets
    // everything go and begins again.
    let (mut tx, standing, agent, templates) = loop {
        let mut tx = civilization.store.begin().await?;
        let Some(standing) = Standing::of(&mut tx, who.clone()).await? else {
            return Ok(Frame::Forbidden);
        };
        if !judge::agents::holds(&standing, Over::Delete) {
            return Ok(Frame::Forbidden);
        }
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
            break (tx, standing, agent, templates);
        }
    };
    let state = state(civilization, agent.id).await;
    if !judge::agents::over(&standing, Over::Delete, &agent, state) {
        return Ok(Frame::Forbidden);
    }
    if state.active {
        return Ok(Frame::Active);
    }
    // The tools it owns go with it, and one that is working is not taken out from under its ask.
    let owned = tools::of_owner_agent(&mut tx, agent.id).await?;
    for tool in &owned {
        if civilization.live.is_busy(tool.id).await {
            return Ok(Frame::Active);
        }
    }
    let had: Vec<containers::ToolKey> = tools::holds::of_agent(&mut tx, agent.id).await?.into_iter().map(|hold| hold.tool).collect();
    // The rows first, and nothing live touched: its own tools gone,
    // each with its compartment, every other tool it had let go, and
    // then whatever of those templates nothing has any more. One of
    // those that is working refuses the delete, which undoes all of
    // it.
    for tool in &owned {
        if let Some(instance) = database::instance_of_tool(tool, Some(&agent)) {
            database::remove(civilization, &mut tx, &instance).await?;
        }
    }
    let mut removed: Vec<containers::ToolKey> = tools::delete_of_owner_agent(&mut tx, agent.id).await?.into_iter().map(|tool| tool.id).collect();
    tools::holds::release_agent(&mut tx, agent.id).await?;
    let reaped = containers::reap(civilization, &mut tx, &templates).await?;
    for key in &reaped {
        if civilization.live.is_busy(*key).await {
            return Ok(Frame::Active);
        }
    }
    removed.extend(reaped);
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
    for key in left {
        containers::eager::held(civilization, key, diverge_sdk::civilization::lifecycle::Cause::Attachment).await;
    }
    containers::tool_log::forget_agent(civilization, agent.key()).await;
    civilization.live.end_log(agent.id).await;
    logs::remove(&civilization.store, agent.id).await?;
    civilization.live.changed(Kind::Agents);
    civilization.live.changed(Kind::Tools);
    civilization.live.changed(Kind::PostgresCompartments);
    // A tool the agent alone had is had no more, and what it exposed
    // is wanted no more.
    crate::exposures::sync(civilization).await;
    Ok(Frame::Deleted)
}
