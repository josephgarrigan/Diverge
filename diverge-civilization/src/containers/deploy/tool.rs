//! One run of a tool.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::provider::endpoints::containers::tools::run::client::{execute as tools_run, request as tools_request};
use diverge_sdk::shared::mcp::prefix::fold;
use tokio::sync::{Mutex, watch};

use crate::containers::answerers::{Answerer, Registration};
use crate::containers::capable::Needs;
use crate::containers::images::Pulls;
use crate::containers::mcp::Served;
use crate::containers::start::Starting;
use crate::containers::{AgentStamp, Stamp, ToolStamp, called, Holding, Inflight, Key, StartError, ToolHandle, ToolRun, build, idle, permissions, provider, pump_tool, undo_tool};
use crate::civilization::{Civilization, Kind};
use crate::judge::Container;
use crate::store::tools::Tool;
use diverge_sdk::shared::containers::info::Scope;

/// The tool's run, deployed now if it was not up, `cause`
/// being what deployed it: any tool's — lazy or eager, of
/// either scope.
///
/// The rules:
///
/// 1. One start at a time per tool: a second, meanwhile, waits and
///    finds the run the first made. A run live under the row is the
///    answer, and nothing is started.
/// 2. The container is the template's image, limits and arguments,
///    and it is started alone: the agent whose own it is need not be
///    up.
/// 3. It runs on the first candidate provider that will. It runs under the
///    grants its program declared at its registration, kept on its
///    row, its run entered as live under its row with its pump.
/// 4. Its run has the idle clock every tool's run has —
///    [`idle_tool`](crate::containers::idle::idle_tool) — whatever its
///    mode and scope.
/// 5. A per-agent tool whose agent is gone cannot be named and is not
///    started. A failure once the run is made undoes it as
///    [`undo_tool`](crate::containers::undo_tool) states.
///
/// The start runs in a task of its own, waited for: a caller
/// cancelled midway neither tears it nor orphans what it opened.
pub async fn tool(civilization: &Arc<Civilization>, tool: &Tool, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    let (civilization, tool) = (Arc::clone(civilization), tool.clone());
    let started = tokio::spawn(async move {
        // Rule 1.
        let _starting = Starting::hold(&civilization, Key::Tool(tool.id)).await;
        start(&civilization, &tool, cause).await
    });
    started.await.unwrap_or_else(|error| Err(StartError::Unfinished(error.to_string())))
}

async fn start(civilization: &Arc<Civilization>, tool: &Tool, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    let key = tool.id;
    if let Some(run) = civilization.live.tool_run(key).await {
        return Ok(run);
    }
    // A tool is started only with every exposure of its open.
    civilization.exposures.green(key).await.map_err(StartError::Exposure)?;
    let owner = match (tool.scope, tool.owner_agent) {
        (Scope::Template, _) => None,
        (Scope::Instance, None) => return Err(StartError::Gone),
        (Scope::Instance, Some(id)) => {
            let mut conn = civilization.store.acquire().await?;
            let (agent, called) = called(civilization, &mut conn, id).await?.ok_or(StartError::Gone)?;
            Some(AgentStamp::new(&agent, called))
        }
    };
    let stamp = ToolStamp {
        image: tool.declared.image.clone(),
        template: tool.template.clone(),
        owner,
    };
    let limits = tool.limits().map_err(StartError::Document)?;
    let needs = Needs {
        image: Some(tool.declared.image.clone()),
        memory: limits.0,
        disk: limits.1,
    };
    let candidates = provider::candidates(civilization, &needs).await.map_err(StartError::Provider)?;
    let container = build::tool_container(&tool.template, stamp.owner(), &tool.declared, limits);
    let touched = watch::channel(Instant::now()).0;
    let mut last = String::new();
    for identity in candidates {
        // The connection the run rides, picked as the run is asked
        // for and held until it is answered.
        let picked = match civilization.live.provider(&identity).await {
            Ok(picked) => picked,
            Err(down) => {
                last = format!("the provider {identity} is not connected now: {down}");
                continue;
            }
        };
        let connection = picked.connection();
        let answerer = Arc::new(Answerer {
            civilization: Arc::clone(civilization),
            key: Key::Tool(key),
            stamp: Stamp::Tool(stamp.clone()),
            container: Container::Tool(tool.id),
            permissions: Mutex::new(Vec::new()),
            provider: identity.clone(),
            served: Arc::new(Mutex::new(Served::new())),
            pulls: Arc::new(Pulls::new()),
            touched: touched.clone(),
            inflight: Arc::new(Inflight::new()),
            scopes: Arc::new(Inflight::new()),
            holding: Holding::new(),
            kept: Mutex::new(None),
            registration: watch::Sender::new(Registration::Pending),
        });
        let started = tools_run::execute(&picked, &tools_request::Frame(container.clone()), answerer.set()).await;
        drop(picked);
        // The run is answered: its pull is over either way, and so is
        // the wait on its registration.
        answerer.answered(started.is_ok());
        answerer.pulls.release().await;
        let (id, handle, stream) = match started {
            Ok(opened) => opened,
            Err(error) => {
                last = format!("{error:?}");
                continue;
            }
        };
        let permissions = answerer.permissions.lock().await.clone();
        let run = Arc::new(ToolRun {
            id: key,
            stamp: stamp.clone(),
            name: fold(&id.name).unwrap_or_default(),
            provider: identity.clone(),
            connection,
            container: id.id,
            handle: ToolHandle(handle),
            eager: tool.is_eager(),
            holds: civilization.live.holds(key).await,
            scopes: Arc::clone(&answerer.scopes),
            inflight: Arc::new(Inflight::new()),
            files: Arc::new(Inflight::new()),
            touched: touched.clone(),
            ended: watch::channel(false).0,
            tasks: Mutex::new(Vec::new()),
            sessions: Mutex::new(HashMap::new()),
            epoch: civilization.live.epoch().await,
            log: civilization.live.tool_log(&civilization.store, key).await,
            ending: Mutex::new(None),
        });
        // From here a failure is the run's undoing. A server whose
        // name folds to nothing names no tool: there is nothing to
        // serve it under.
        if run.name.is_empty() {
            undo_tool(civilization, run, false).await;
            return Err(StartError::Run(crate::containers::start::unnamed(&id.name)));
        }
        if let Err(error) = permissions::record(civilization, Container::Tool(tool.id), &permissions).await {
            undo_tool(civilization, run, false).await;
            return Err(error.into());
        }
        crate::containers::lifecycle::deployed(civilization.store.clone(), run.id, Arc::clone(&run.log), run.epoch, identity.clone(), cause).await;
        if let Ok(mut conn) = civilization.store.acquire().await {
            let _ = crate::store::tools::set_deployed(&mut conn, tool.id, chrono::Utc::now()).await;
        }
        civilization.live.insert_tool(Arc::clone(&run)).await;
        civilization.live.changed(Kind::Tools);
        civilization.live.nudge_capacity(&identity);
        // Spawned and kept under the tasks' lock, while the run is still
        // the live one: an end meanwhile drains it after.
        {
            let mut tasks = run.tasks.lock().await;
            if civilization.live.is_tool_run(&run).await {
                tasks.push(tokio::spawn(pump_tool::pump_tool(Arc::clone(civilization), Arc::clone(&run), stream)).abort_handle());
                // Rule 4.
                tasks.push(tokio::spawn(idle::idle_tool(Arc::clone(civilization), Arc::clone(&run))).abort_handle());
            }
        }
        return Ok(run);
    }
    Err(StartError::Run(last))
}
