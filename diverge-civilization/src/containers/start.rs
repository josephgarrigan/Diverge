//! Starting a run: the container made from the record.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::provider::endpoints::containers::agents::run::client::{execute as agents_run, request as agents_request};
use tokio::sync::{Mutex, watch};

use super::answerers::Answerer;
use super::images::{self, Pulls};
use super::capable::Needs;
use super::lifecycle;
use super::mcp::{Kind as ServedKind, Served};
use super::{AgentRun, Gate, Holding, Inflight, activity, deploy, Key, StartError, build, idle, provider, pump, stop, AgentStamp, CallerStamp, Stamp, called};
use crate::civilization::{Civilization, Kind};
use crate::judge::Container;
use crate::store::agents::Agent;
use crate::store::tools as tool_records;
use crate::store::{agents, agents_templates};

/// The agent's run, started now if it was not up, `cause` being what
/// started it: the providers it
/// may run on found, every tool it has served,
/// the run opened on the first provider that runs it, its id taken,
/// every tool it is served deployed — see [`start_agent`]'s setup rules — the log told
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
        let starting = Starting::hold(&civilization, Key::Agent(agent.id)).await;
        if let Some(run) = civilization.live.agent_run(agent.id).await {
            if run.claim().await {
                return Ok(run);
            }
            // A run the idle clock has marked ending, as this use came,
            // is waited out, and the agent started again: the use is
            // put to a run that stays.
            run.gone().await;
        }
        match start_agent(&civilization, &agent, cause, &starting).await {
            Ok(run) => Ok(run),
            Err(error) => {
                let log = civilization.live.log(&civilization.logs, &civilization.store, agent.id).await;
                let item = crate::logs::agent_error(diverge_sdk::shared::error::Error(serde_json::json!({
                    "kind": "start",
                    "error": error.to_string(),
                })));
                lifecycle::note(&civilization.logs, &log, item, None).await;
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
///
/// # A start ends with its record
///
/// A program may take as long as it needs to register, so a start may
/// never end by itself; its agent or tool deleted, it is given up. The
/// entry is there before the record is read, and a delete is
/// [said](crate::civilization::Live::deleted) after it committed: a
/// start that did not read the delete hears it.
pub struct Starting {
    /// The civilization whose map the entry is in.
    civilization: Arc<Civilization>,
    /// Whose start it is.
    key: Key,
    /// The lock, held, and the entry it is of; taken at the drop, so the
    /// entry is unshared before it is looked at.
    held: Option<(tokio::sync::OwnedMutexGuard<()>, Arc<Start>)>,
    /// Whether the record went while the start is made.
    deleted: watch::Receiver<bool>,
}

/// What the starts of one agent or tool share: see [`Starting`].
#[derive(Default)]
pub struct Start {
    /// Held by the one start made at a time.
    pub lock: Arc<Mutex<()>>,
    /// Set once the record is gone.
    pub deleted: watch::Sender<bool>,
}

impl Starting {
    /// The start lock of `key`, waited for and held.
    pub(crate) async fn hold(civilization: &Arc<Civilization>, key: Key) -> Starting {
        let start = civilization.live.starting(key).await;
        let deleted = start.deleted.subscribe();
        let held = Arc::clone(&start.lock).lock_owned().await;
        Starting { civilization: Arc::clone(civilization), key, held: Some((held, start)), deleted }
    }

    /// What `work` comes to, or `None`, and `work` dropped, once the
    /// record is gone.
    pub(crate) async fn unless_deleted<F: Future>(&self, work: F) -> Option<F::Output> {
        let mut deleted = self.deleted.clone();
        tokio::select! {
            done = work => Some(done),
            Ok(_) = deleted.wait_for(|deleted| *deleted) => None,
        }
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
/// 1. **What it is served is what it has**, read from the records before
///    any provider is asked: the tools of its template, as the template
///    lists them, and those attached to it, in the order they were. The
///    setup's hold on them — [`Holding`] — begins as soon as the
///    container's id is out, so an attempt that fails has held nothing.
/// 2. **Every served tool is deployed, at once, and waited for** —
///    [`deploy::served`] — of either scope, lazy or eager.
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
///    message's own hold, so the tools are held from the setup
///    to the loop with no moment between. A start for anything else
///    lets the tools go as it ends, and their idle countdowns begin.
/// 5. **The agent deleted ends it**, at whichever container it waits
///    on, its own or a tool's: see [`Starting`].
async fn start_agent(civilization: &Arc<Civilization>, agent: &Agent, cause: Cause, starting: &Starting) -> Result<Arc<AgentRun>, StartError> {
    let (template, had, called) = {
        let mut conn = civilization.store.acquire().await?;
        let (_, called) = called(civilization, &mut conn, agent.id).await?.ok_or(StartError::NoAgent)?;
        let template = agents_templates::by_id(&mut conn, &agent.template, false)
            .await?
            .ok_or_else(|| StartError::NoTemplate(agent.template.clone()))?;
        // Setup rule 1: in the order it came to have them, so the
        // prefixes are the same at every run.
        let mut had = Vec::new();
        for hold in tool_records::holds::of_agent(&mut conn, agent.id).await? {
            if let Some(tool) = tool_records::by_id(&mut conn, hold.tool, false).await? {
                had.push((tool.id, tool.template.clone(), ServedKind::of(&tool)));
            }
        }
        (template, had, called)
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
        for (id, template, kind) in &had {
            set.insert(*id, template, *kind);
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
            provider: identity.clone(),
            served: Arc::clone(&served),
            pulls: Arc::new(Pulls::new()),
            touched: touched.clone(),
            inflight: Arc::clone(&inflight),
            scopes: Arc::clone(&scopes),
        });
        let opened = starting.unless_deleted(agents_run::execute(&picked, &agents_request::Frame(container.clone()), answerer.set())).await;
        drop(picked);
        // The run is answered, or given up: its pull is over either way.
        answerer.pulls.release().await;
        // Setup rule 5.
        let opened = opened.ok_or(StartError::NoAgent)?;
        let (id, handle, stream) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                last = format!("{error}");
                continue;
            }
        };
        // Setup rule 1.
        holding.begin(civilization, &served).await;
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
            log: civilization.live.log(&civilization.logs, &civilization.store, agent.id).await,
            ending: Mutex::new(None),
            ended: watch::channel(false).0,
        });
        // Setup rules 2, 3 and 5.
        let failed = match starting.unless_deleted(deploy::served(civilization, &run.served, Cause::AgentDeployed)).await {
            Some(Ok(())) => None,
            Some(Err((name, reason))) => Some(StartError::Tool { name, reason }),
            None => Some(StartError::NoAgent),
        };
        if let Some(error) = failed {
            stop::undo_agent(civilization, run, false).await;
            return Err(error);
        }
        lifecycle::deployed(&civilization.logs, &run.log, run.epoch, identity.clone(), cause).await;
        // From here a failure is the run's undoing: its container and
        // its `deployed`.
        let recorded: Result<(), crate::store::Error> = async {
            let mut conn = civilization.store.acquire().await?;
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
        // An agent deleted while it was starting: its delete stops the run
        // it finds live, so one that went before this was live is found
        // gone here, and one that goes after finds it. A store that will
        // not say fails the start: a run is left up only for an agent
        // known to be there.
        let there = match civilization.store.acquire().await {
            Ok(mut conn) => agents::by_id(&mut conn, agent.id, false).await,
            Err(error) => Err(error),
        };
        let gone = match there {
            Ok(Some(_)) => None,
            Ok(None) => Some(StartError::NoAgent),
            Err(error) => Some(error.into()),
        };
        if let Some(error) = gone {
            stop::undo_agent(civilization, run, true).await;
            return Err(error);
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
