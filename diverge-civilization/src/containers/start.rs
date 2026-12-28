//! Starting a run: the container made from the record.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::provider::endpoints::containers::agents::run::client::{execute as agents_run, request as agents_request};
use tokio::sync::{Mutex, watch};

use super::answerers::{Answerer, Registration};
use super::images::{self, Pulls};
use super::capable::Needs;
use super::lifecycle;
use super::mcp::{How, Kind as ServedKind, Served};
use super::{AgentRun, Gate, Holding, Inflight, activity, deploy, Key, StartError, build, idle, provider, pump, eager, stop, AgentStamp, CallerStamp, Stamp, called};
use crate::civilization::{Civilization, Kind};
use crate::judge::Container;
use crate::store::agents::Agent;
use crate::store::tools as tool_records;
use crate::store::{agents, agents_templates};

/// The agent's run, started now if it was not up, `cause` being what
/// started it: the providers it
/// may run on found, the attached tools served,
/// the run opened on the first provider that runs it — its
/// dependencies deployed meanwhile — its dependencies settled to none
/// when its program declared none, its id taken, every tool it is
/// served deployed — see [`start_agent`]'s setup rules — the log told
/// it began, the pump and the idle clock running. A start that fails
/// keeps an `Error` item in the log;
/// one that fails after
/// its run was made is undone as [`undo_agent`](stop::undo_agent)
/// states. The start runs in a task of its own, waited for: a caller
/// cancelled midway — an exchange aborted with its scope — neither
/// tears it nor orphans what it opened.
pub async fn agent(civilization: &Arc<Civilization>, agent: &Agent, cause: Cause) -> Result<Arc<AgentRun>, StartError> {
    let (civilization, agent) = (Arc::clone(civilization), agent.clone());
    let started = tokio::spawn(async move {
        let _starting = Starting::hold(&civilization, Key::Agent(agent.id)).await;
        if let Some(run) = civilization.live.agent_run(agent.id).await {
            if run.claim().await {
                return Ok(run);
            }
            // A run the idle clock has marked ending, as this use came,
            // is waited out, and the agent started again: the use is
            // put to a run that stays.
            run.gone().await;
        }
        match start_agent(&civilization, &agent, cause).await {
            Ok(run) => Ok(run),
            Err(error) => {
                let log = civilization.live.log(&civilization.store, agent.id).await;
                let item = crate::logs::agent_error(diverge_sdk::shared::error::Error(serde_json::json!({
                    "kind": "start",
                    "error": error.to_string(),
                })));
                let _ = lifecycle::note(civilization.store.clone(), agent.id, log, item).await;
                civilization.live.changed(Kind::Agents);
                Err(error)
            }
        }
    });
    started.await.unwrap_or_else(|error| Err(StartError::Unfinished(error.to_string())))
}

/// The start lock of one agent or tool, held for the length of its
/// start (see [`starting`](crate::civilization::Live::starting)): let go
/// however the start ends — returned, failed, panicked — and the
/// lock's entry then forgotten once nobody else holds it, and a
/// tool's holds with it where the start left no run and they hold
/// nothing. A drop
/// cannot wait on the live map's lock, so that is a task of its own.
pub struct Starting {
    /// The civilization whose map the entry is in.
    civilization: Arc<Civilization>,
    /// Whose start it is.
    key: Key,
    /// The lock, held; taken at the drop, so the entry is unshared
    /// before it is looked at.
    held: Option<tokio::sync::OwnedMutexGuard<()>>,
}

impl Starting {
    /// The start lock of `key`, waited for and held.
    pub(crate) async fn hold(civilization: &Arc<Civilization>, key: Key) -> Starting {
        let lock = civilization.live.starting(key).await;
        let held = lock.lock_owned().await;
        Starting { civilization: Arc::clone(civilization), key, held: Some(held) }
    }
}

impl Drop for Starting {
    fn drop(&mut self) {
        drop(self.held.take());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (civilization, key) = (Arc::clone(&self.civilization), self.key);
            runtime.spawn(async move {
                civilization.live.started(key).await;
                if let Key::Tool(tool) = key {
                    civilization.live.release_holds(tool).await;
                }
            });
        }
    }
}

/// One start of an agent. Its SETUP, the part of it the agent's tools
/// are held through, by these rules:
///
/// 1. **The setup's hold begins at the registration.** Where the
///    program declared a dependency, the registration begins it, once
///    the declaration is on record — see
///    [`deploy`](super::deploy::deploy). Where it declared nothing it
///    is registered for nothing, and the hold begins as soon as the
///    container's id is out. From there the agent holds every tool it
///    is served — [`Holding`]. Tools the program declared on an
///    earlier start and not on this one are not served, not held and
///    not touched.
/// 2. **Every served tool is deployed, at once, and waited for** —
///    [`deploy::served`]: every tool its program declared and every
///    one its record lists, of either scope, lazy or eager.
///    This is before the run's `deployed` is kept: an agent whose
///    tools are not all up did not come up.
/// 3. **One that cannot be deployed fails the start**, naming it —
///    [`StartError::Tool`] — and so fails whatever asked for the
///    start: the message, the file operation, the connect. The run is
///    undone, the hold let go, and what did come up is left to its own
///    idle clock; no other provider is tried, since the tool's
///    failure is not this provider's.
/// 4. **The hold ends with the start**, unless the start was made for
///    a message: then the setup's count is kept on the run —
///    `arrival` — until the agent's outbox pump has entered the
///    message's own hold, so the tools are held from the registration
///    to the loop with no moment between. A start for anything else
///    lets the tools go as it ends, and their idle countdowns begin.
/// 5. **An attempt that fails lets go.** A provider that does not run
///    the container ends that attempt's hold; the next attempt's
///    registration begins its own.
async fn start_agent(civilization: &Arc<Civilization>, agent: &Agent, cause: Cause) -> Result<Arc<AgentRun>, StartError> {
    let (template, listed, called) = {
        let mut conn = civilization.store.acquire().await?;
        let (_, called) = called(civilization, &mut conn, agent.id).await?.ok_or(StartError::NoAgent)?;
        let template = agents_templates::by_id(&mut conn, &agent.template, false)
            .await?
            .ok_or_else(|| StartError::NoTemplate(agent.template.clone()))?;
        // The tools the agent's record lists, in the order it came to
        // have them, so the prefixes are the same at every run. What
        // its program declares is its registration's to say, and is
        // served as that says.
        let mut listed = Vec::new();
        for hold in tool_records::holds::of_agent(&mut conn, agent.id).await? {
            if !hold.listed {
                continue;
            }
            if let Some(tool) = tool_records::by_id(&mut conn, hold.tool, false).await? {
                listed.push((tool.id, tool.template.clone(), ServedKind::of(&tool)));
            }
        }
        (template, listed, called)
    };
    // What the container needs is the image's own to say: its
    // document, and what the template adds to it.
    let document = images::document(civilization, &build::image(&template.template.image)).await?.map_err(StartError::Document)?;
    let limits = images::limits(&document, template.template.extra_memory, template.template.extra_disk).map_err(StartError::Document)?;
    let needs = Needs {
        image: Some(build::image(&template.template.image)),
        memory: limits.0,
        disk: limits.1,
    };
    let candidates = provider::candidates(civilization, &needs)
        .await
        .map_err(StartError::Provider)?;
    let container = build::container(&agent.template, agent.index, &template.template, limits);
    let stamp = CallerStamp { agent: AgentStamp::new(agent, called), image: container.image.clone() };
    let served = Arc::new(Mutex::new(Served::new()));
    {
        let mut set = served.lock().await;
        for (id, template, kind) in &listed {
            set.insert(*id, template, *kind, How::Listed);
        }
    }
    let touched = watch::channel(Instant::now()).0;
    let inflight = Arc::new(Inflight::new());
    let files = Arc::new(Inflight::new());
    let scopes = Arc::new(Inflight::new());
    let holding = Holding::new();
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
            key: Key::Agent(agent.id),
            stamp: Stamp::Agent(stamp.clone()),
            container: Container::Agent(agent.id),
            permissions: Mutex::new(Vec::new()),
            provider: identity.clone(),
            served: Arc::clone(&served),
            pulls: Arc::new(Pulls::new()),
            touched: touched.clone(),
            inflight: Arc::clone(&inflight),
            scopes: Arc::clone(&scopes),
            holding: Arc::clone(&holding),
            kept: Mutex::new(None),
            registration: watch::Sender::new(Registration::Pending),
        });
        let opened = agents_run::execute(&picked, &agents_request::Frame(container.clone()), answerer.set()).await;
        drop(picked);
        // The run is answered: its pull is over either way, and so is
        // the wait on its registration.
        answerer.answered(opened.is_ok());
        answerer.pulls.release().await;
        let (id, handle, stream) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                // What this attempt's registration declared goes with
                // it — the next attempt registers anew — and what the
                // agent's record lists stays.
                served.lock().await.undeclare_except(&[]);
                // Setup rule 5.
                holding.forget(civilization).await;
                last = format!("{error:?}");
                continue;
            }
        };
        if answerer.kept.lock().await.is_none() {
            eager::settle(civilization, agent.id).await;
        }
        // Setup rule 1: begun by the registration where there was
        // one, and here where the program declared nothing.
        holding.begin(civilization, &served, &[]).await;
        let run = Arc::new(AgentRun {
            id: agent.id,
            stamp,
            provider: identity.clone(),
            connection,
            container: id.id,
            handle,
            loop_active: watch::channel(false).0,
            inactives: watch::channel(0).0,
            inflight,
            files,
            scopes,
            touched,
            served,
            holding: Arc::clone(&holding),
            arrival: Mutex::new(None),
            messages: Arc::new(Mutex::new(HashMap::new())),
            pending: Arc::new(Inflight::new()),
            gate: Mutex::new(Gate { ending: false }),
            tasks: Mutex::new(Vec::new()),
            epoch: civilization.live.epoch().await,
            index: Mutex::new(0),
            decisions: Mutex::new(None),
            log: civilization.live.log(&civilization.store, agent.id).await,
            ending: Mutex::new(None),
            ended: watch::channel(false).0,
        });
        // Setup rules 2 and 3.
        if let Err((name, reason)) = deploy::served(civilization, &run.served, deploy::Causes::SETUP).await {
            stop::undo_agent(civilization, run, false).await;
            return Err(StartError::Tool { name, reason });
        }
        lifecycle::deployed(civilization.store.clone(), run.id, Arc::clone(&run.log), run.epoch, identity.clone(), cause).await;
        // From here a failure is the run's undoing: its container, its
        // dependencies and its `deployed`. What its program
        // declared it may ask of the civilization is kept on its row.
        let permissions = answerer.permissions.lock().await.clone();
        let recorded: Result<(), crate::store::Error> = async {
            let mut conn = civilization.store.acquire().await?;
            agents::set_permissions(&mut conn, agent.id, &permissions).await?;
            agents::set_deployed(&mut conn, agent.id, &identity, Utc::now()).await?;
            Ok(())
        }
        .await;
        if let Err(error) = recorded {
            stop::undo_agent(civilization, run, false).await;
            return Err(error.into());
        }
        civilization.live.insert_agent(Arc::clone(&run)).await;
        civilization.live.changed(Kind::Agents);
        civilization.live.nudge_capacity(&run.provider);
        // The tasks are spawned and kept under their lock, taken first,
        // and only while the run is still the live one: an end that
        // comes meanwhile drains them after, and one that came already
        // drained none of these.
        // The run's coming up is a use: `touched` was made before any
        // provider was asked, and a start that took longer than
        // `idle_seconds` would otherwise hand the idle clock a deadline
        // already past, to stop the run before whoever started it had
        // it. See rule 2 of `idle`.
        run.touched.send_replace(Instant::now());
        {
            let mut tasks = run.tasks.lock().await;
            if civilization.live.is_agent_run(&run).await {
                let pumping = tokio::spawn(pump::pump(Arc::clone(civilization), Arc::clone(&run), stream));
                let clock = tokio::spawn(idle::idle(Arc::clone(civilization), Arc::clone(&run)));
                let watching = tokio::spawn(activity::activity(Arc::clone(civilization), Arc::clone(&run)));
                tasks.extend([pumping.abort_handle(), clock.abort_handle(), watching.abort_handle()]);
            }
        }
        // Setup rule 4.
        let setup = run.holding.end().await;
        if cause == Cause::Message {
            *run.arrival.lock().await = setup;
        }
        return Ok(run);
    }
    Err(StartError::Run(last))
}

/// A start's refusal of a tool whose server's name folds to nothing.
pub(super) fn unnamed(name: &str) -> String {
    format!("the tool's server names itself `{name}`, which holds no letter or digit to name its tools by")
}
