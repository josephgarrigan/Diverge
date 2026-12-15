//! Starting a run: the container made from the record.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use diverge_sdk::shared::mcp::attestation;
use diverge_sdk::shared::mcp::prefix::fold;
use diverge_sdk::shared::relay::Relay;
use diverge_sdk::daemon::agent_log::{self as log, Item};
use diverge_sdk::daemon::lifecycle::Cause;
use diverge_sdk::daemon::endpoints::tools::connect::client::{execute as tools_connect, request as connect_request};
use diverge_sdk::daemon::{key, reference};
use diverge_sdk::provider::endpoints::containers::agents::run::client::{execute as agents_run, request as agents_request};
use tokio::sync::{Mutex, watch};

use super::answerers::{Answerer, Registration};
use super::images::{self, Pulls};
use super::capable::Needs;
use super::effective::Effective;
use super::fuse::Mounts;
use super::lifecycle::{self, End};
use super::mcp::{How, Kind as ServedKind, Served};
use super::{AgentRun, Gate, Holding, Inflight, activity, deploy, Key, StartError, ToolHandle, ToolRun, build, idle, lost, provider, pump, sender_of_agent, eager, stop};
use crate::daemon::{Daemon, Kind};
use crate::daemons;
use crate::judge::Container;
use crate::store::agents::Agent;
use crate::store::tools::{self as tool_records, RemoteTool, Where};
use crate::store::{agents, agents_templates};

/// The agent's run, started now if it was not up, `cause` being what
/// started it: the providers it
/// may run on found, the mounts served, the attached tools served,
/// the run opened on the first provider that runs it — its
/// dependencies deployed meanwhile, those that mount its files stopped
/// again when that provider does not — its dependencies settled to none
/// when its program declared none, its id taken, every tool it is
/// served deployed — see [`start_agent`]'s setup rules — the log told
/// it began, the pump and the idle clock running. A start that fails
/// keeps an `Error` item in the log, and the mounts opened are let go;
/// one that fails after
/// its run was made is undone as [`undo_agent`](stop::undo_agent)
/// states. The start runs in a task of its own, waited for: a caller
/// cancelled midway — an exchange aborted with its scope — neither
/// tears it nor orphans what it opened.
pub async fn agent(daemon: &Arc<Daemon>, agent: &Agent, cause: Cause) -> Result<Arc<AgentRun>, StartError> {
    let (daemon, agent) = (Arc::clone(daemon), agent.clone());
    let started = tokio::spawn(async move {
        let _starting = Starting::hold(&daemon, Key::Agent(agent.id)).await;
        if let Some(run) = daemon.live.agent_run(agent.id).await {
            return Ok(run);
        }
        match start_agent(&daemon, &agent, cause).await {
            Ok(run) => Ok(run),
            Err(error) => {
                let log = daemon.live.log(&daemon.store, agent.id).await;
                let item = Item::Error(log::Error {
                    r#type: Default::default(),
                    error: diverge_sdk::shared::error::Error(serde_json::json!({
                        "kind": "start",
                        "error": error.to_string(),
                    })),
                });
                let _ = lifecycle::note(daemon.logs.clone(), agent.id, log, item).await;
                daemon.live.changed(Kind::Agents);
                Err(error)
            }
        }
    });
    started.await.unwrap_or_else(|error| Err(StartError::Unfinished(error.to_string())))
}

/// [`agent`], as a future whose type is named: what a dependency
/// tool's deploy starts its agent by. An agent's start deploys the
/// tools its program declares, and the deploy of a tool that mounts
/// its agent's files starts its agent, so the two futures would each
/// hold the other; naming this one's type here is what lets the
/// compiler close the two.
pub fn agent_for(daemon: Arc<Daemon>, record: Agent, cause: Cause) -> Pin<Box<dyn Future<Output = Result<Arc<AgentRun>, StartError>> + Send>> {
    Box::pin(async move { agent(&daemon, &record, cause).await })
}

/// The start lock of one agent or tool, held for the length of its
/// start (see [`starting`](crate::daemon::Live::starting)): let go
/// however the start ends — returned, failed, panicked — and the
/// lock's entry then forgotten once nobody else holds it, and a
/// tool's holds with it where the start left no run and they hold
/// nothing. A drop
/// cannot wait on the live map's lock, so that is a task of its own.
pub struct Starting {
    /// The daemon whose map the entry is in.
    daemon: Arc<Daemon>,
    /// Whose start it is.
    key: Key,
    /// The lock, held; taken at the drop, so the entry is unshared
    /// before it is looked at.
    held: Option<tokio::sync::OwnedMutexGuard<()>>,
}

impl Starting {
    /// The start lock of `key`, waited for and held.
    pub(crate) async fn hold(daemon: &Arc<Daemon>, key: Key) -> Starting {
        let lock = daemon.live.starting(key).await;
        let held = lock.lock_owned().await;
        Starting { daemon: Arc::clone(daemon), key, held: Some(held) }
    }
}

impl Drop for Starting {
    fn drop(&mut self) {
        drop(self.held.take());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (daemon, key) = (Arc::clone(&self.daemon), self.key);
            runtime.spawn(async move {
                daemon.live.started(key).await;
                if let Key::Tool(tool) = key {
                    daemon.live.release_holds(tool).await;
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
///    one its record lists, of either scope, lazy or eager, this
///    daemon's or another's.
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
async fn start_agent(daemon: &Arc<Daemon>, agent: &Agent, cause: Cause) -> Result<Arc<AgentRun>, StartError> {
    let (template, listed) = {
        let mut conn = daemon.store.acquire().await?;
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
            match tool_records::where_is(&mut conn, hold.tool).await? {
                Some(Where::Here) => {
                    if let Some(tool) = tool_records::by_id(&mut conn, hold.tool, false).await? {
                        listed.push((tool.id, tool.template.clone(), ServedKind::of(&tool)));
                    }
                }
                Some(Where::Remote) => {
                    if let Some(tool) = tool_records::remote_by_id(&mut conn, hold.tool).await? {
                        listed.push((tool.id, tool.template, ServedKind::Remote));
                    }
                }
                None => {}
            }
        }
        (template, listed)
    };
    // The template's provider and mounts, and the agent's own after
    // them.
    let effective = Effective::of_agent(&template.template, agent);
    let volumes = effective.volume_mounts.as_slice();
    // What the container needs is the image's own to say: its
    // document, and what the template adds to it.
    let document = images::document(daemon, &build::image(&template.template.image)).await?.map_err(StartError::Document)?;
    let limits = images::limits(&document, template.template.extra_memory, template.template.extra_disk).map_err(StartError::Document)?;
    let needs = Needs {
        volume_modes: volumes.iter().map(|mount| mount.volume_mode).collect(),
        image: Some(build::image(&template.template.image)),
        memory: limits.0,
        disk: super::capable::overlay(limits.1, volumes),
    };
    let candidates = provider::candidates(daemon, effective.provider.as_ref(), &needs)
        .await
        .map_err(StartError::Provider)?;
    let mounts = Arc::new(
        Mounts::build(daemon, &effective.fuse_file_mounts, &effective.fuse_directory_mounts)
            .await
            .map_err(StartError::mounts)?,
    );
    let container = build::container(&agent.template, agent.index, &template.template, limits, volumes, &mounts).await;
    let image = container.image.clone();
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
    for (identity, handle) in candidates {
        let answerer = Arc::new(Answerer {
            daemon: Arc::clone(daemon),
            key: Key::Agent(agent.id),
            caller: Some(attestation::Caller::Agent(attestation::Agent {
                image: image.clone(),
                key: agent.key(),
            })),
            sender: sender_of_agent(agent),
            container: Container::Agent(agent.id),
            permissions: Mutex::new(Vec::new()),
            provider: identity.clone(),
            mounts: Arc::clone(&mounts),
            served: Arc::clone(&served),
            pulls: Arc::new(Pulls::new()),
            touched: touched.clone(),
            inflight: Arc::clone(&inflight),
            files: Arc::clone(&files),
            scopes: Arc::clone(&scopes),
            holding: Arc::clone(&holding),
            kept: Mutex::new(None),
            registration: watch::Sender::new(Registration::Pending),
        });
        let opened = agents_run::execute(&handle, &agents_request::Frame(container.clone()), answerer.set()).await;
        // The run is answered: its pull is over either way, and so is
        // the wait on its registration.
        answerer.answered(opened.is_ok());
        answerer.pulls.release().await;
        let (id, handle, stream) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                // What this attempt's registration declared goes with
                // it — the next attempt registers anew — and what the
                // agent's record lists stays. The agent's own tools,
                // which may mount this attempt's container, are
                // stopped either way.
                let own = {
                    let mut set = served.lock().await;
                    let own = set.own();
                    set.undeclare_except(&[]);
                    own
                };
                stop::stop_mounted(daemon, &own, End::Expected).await;
                // Setup rule 5.
                holding.forget(daemon).await;
                last = format!("{error:?}");
                continue;
            }
        };
        if answerer.kept.lock().await.is_none() {
            eager::settle(daemon, agent.id).await;
        }
        // Setup rule 1: begun by the registration where there was
        // one, and here where the program declared nothing.
        holding.begin(daemon, &served, &[]).await;
        let run = Arc::new(AgentRun {
            id: agent.id,
            attestation: attestation::Caller::Agent(attestation::Agent {
                image,
                key: agent.key(),
            }),
            sender: sender_of_agent(agent),
            provider: identity.clone(),
            container: id.id,
            handle,
            loop_active: watch::channel(false).0,
            inactives: watch::channel(0).0,
            inflight,
            files,
            scopes,
            touched,
            mounts,
            volumes: effective.volumes(),
            served,
            holding: Arc::clone(&holding),
            arrival: Mutex::new(None),
            messages: Arc::new(Mutex::new(HashMap::new())),
            pending: Arc::new(Inflight::new()),
            gate: Mutex::new(Gate { ending: false }),
            tasks: Mutex::new(Vec::new()),
            edits: Mutex::new(()),
            epoch: daemon.live.epoch().await,
            index: Mutex::new(0),
            decisions: Mutex::new(None),
            log: daemon.live.log(&daemon.store, agent.id).await,
            ending: Mutex::new(None),
            ended: watch::channel(false).0,
        });
        // Setup rules 2 and 3.
        if let Err((name, reason)) = deploy::served(daemon, &run.served, &deploy::Mounted::of(&run), deploy::Causes::SETUP).await {
            stop::undo_agent(daemon, run, false).await;
            return Err(StartError::Tool { name, reason });
        }
        lifecycle::deployed(daemon.logs.clone(), run.id, Arc::clone(&run.log), run.epoch, identity.clone(), cause).await;
        // From here a failure is the run's undoing: its container, its
        // dependencies, its mounts and its `deployed`. What its program
        // declared it may ask of the daemon is kept on its row.
        let permissions = answerer.permissions.lock().await.clone();
        let recorded: Result<(), crate::store::Error> = async {
            let mut conn = daemon.store.acquire().await?;
            agents::set_permissions(&mut conn, agent.id, &permissions).await?;
            agents::set_deployed(&mut conn, agent.id, &identity, Utc::now()).await?;
            Ok(())
        }
        .await;
        if let Err(error) = recorded {
            stop::undo_agent(daemon, run, false).await;
            return Err(error.into());
        }
        daemon.live.insert_agent(Arc::clone(&run)).await;
        daemon.live.changed(Kind::Agents);
        daemon.live.nudge_capacity(&run.provider);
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
            if daemon.live.is_agent_run(&run).await {
                let pumping = tokio::spawn(pump::pump(Arc::clone(daemon), Arc::clone(&run), stream));
                let clock = tokio::spawn(idle::idle(Arc::clone(daemon), Arc::clone(&run)));
                let watching = tokio::spawn(activity::activity(Arc::clone(daemon), Arc::clone(&run)));
                // A mount's serve lost is the run's end: see `lost_agent`.
                let losing = tokio::spawn(lost::lost_agent(Arc::clone(&run)));
                tasks.extend([pumping.abort_handle(), clock.abort_handle(), watching.abort_handle(), losing.abort_handle()]);
            }
        }
        // Setup rule 4.
        let setup = run.holding.end().await;
        if cause == Cause::Message {
            *run.arrival.lock().await = setup;
        }
        return Ok(run);
    }
    mounts.stop().await;
    Err(StartError::Run(last))
}

/// The remote tool's run, connected now, `cause` being what
/// connected it: the daemon its record
/// names connected to, over the one connection to it, and that
/// daemon's connect opened naming the tool, relayed along the record's
/// route when it has one, which starts the container on the daemon
/// that runs it and carries the tool's MCP exchanges from then on.
/// Nothing of the container is this daemon's: no mount, no
/// provider reserved, no permission kept. The waiter takes the run down
/// when the connect scope ends, which the other daemon finishes when
/// the tool's run ends there; the idle clock ends it `idle_seconds`
/// after the last hold left it. A remote tool is never a
/// eager tool here. The start runs in a task of its own, waited for, as a
/// tool's does.
pub async fn remote(daemon: &Arc<Daemon>, tool: &RemoteTool, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    let (daemon, tool) = (Arc::clone(daemon), tool.clone());
    let started = tokio::spawn(async move {
        let _starting = Starting::hold(&daemon, Key::Tool(tool.id)).await;
        if let Some(run) = daemon.live.tool_run(tool.id).await {
            return Ok(run);
        }
        start_remote(&daemon, &tool, cause).await
    });
    started.await.unwrap_or_else(|error| Err(StartError::Unfinished(error.to_string())))
}

async fn start_remote(daemon: &Arc<Daemon>, tool: &RemoteTool, cause: Cause) -> Result<Arc<ToolRun>, StartError> {
    let record = {
        let mut conn = daemon.store.acquire().await?;
        crate::store::daemons::by_id(&mut conn, tool.remote.daemon, false).await?
    };
    let record = record.ok_or(StartError::NoDaemon(tool.remote.daemon))?;
    let peer = daemons::connect(daemon, &record).await.map_err(StartError::Daemon)?;
    // The connect relayed along the record's route, when it has one:
    // each hop served as an account, as any relay is.
    // The tool as the daemon that runs it names it: by its template,
    // and the agent it is for there, or nobody in particular.
    let request = connect_request::Frame {
        tool: reference::Tool {
            template: tool.template.clone(),
            owner: match &tool.remote.agent {
                Some(agent) => reference::Owner::Agent(agent.clone()),
                None => reference::Owner::Template,
            },
        },
        relay: (!tool.remote.route.is_empty()).then(|| Relay(tool.remote.route.clone())),
    };
    let connected = tools_connect::execute(&peer.connected.handle, &request)
        .await
        .map_err(|error| StartError::Run(connect_failed(&error)))?;
    let attestation = attestation::Tool {
        image: connected.image().clone(),
        template: connected.template().to_string(),
        owner: key::Owner::Daemon(tool.remote.clone()),
    };
    let identity = peer.provider.clone();
    let key = tool.id;
    let name = connected.name().to_string();
    let run = Arc::new(ToolRun {
        id: key,
        attestation,
        // Another daemon's tool is no party of its own: it stands as
        // whoever first listed it here.
        sender: tool.creator.clone(),
        name: fold(&name).unwrap_or_default(),
        provider: identity.clone(),
        container: None,
        handle: ToolHandle::Connected(connected),
        eager: false,
        connections: Mutex::new(HashSet::new()),
        held: watch::channel(false).0,
        holds: daemon.live.holds(key).await,
        // A remote tool's program is another daemon's, and opens
        // nothing on this one.
        scopes: Arc::new(Inflight::new()),
        agent: Mutex::new(None),
        inflight: Arc::new(Inflight::new()),
        files: Arc::new(Inflight::new()),
        touched: watch::channel(Instant::now()).0,
        mounts: Arc::new(Mounts::empty()),
        volumes: Vec::new(),
        ended: watch::channel(false).0,
        tasks: Mutex::new(Vec::new()),
        edits: Mutex::new(()),
        sessions: Mutex::new(HashMap::new()),
        epoch: daemon.live.epoch().await,
        log: daemon.live.tool_log(&daemon.store, key).await,
        ending: Mutex::new(None),
    });
    // A server whose name folds to nothing names no tool: the other
    // daemon told one this daemon can serve nothing under.
    if run.name.is_empty() {
        stop::undo_tool(daemon, run, false).await;
        return Err(StartError::Run(unnamed(&name)));
    }
    lifecycle::deployed(daemon.logs.clone(), run.id, Arc::clone(&run.log), run.epoch, identity, cause).await;
    // From here a failure is the run's undoing: its connect and its
    // `deployed`.
    let recorded: Result<(), crate::store::Error> = async {
        let mut conn = daemon.store.acquire().await?;
        tool_records::set_deployed(&mut conn, tool.id, Utc::now()).await?;
        Ok(())
    }
    .await;
    if let Err(error) = recorded {
        stop::undo_tool(daemon, run, false).await;
        return Err(error.into());
    }
    daemon.live.insert_tool(Arc::clone(&run)).await;
    daemon.live.changed(Kind::Tools);
    // Spawned and kept under the tasks' lock, while the run is still
    // the live one, as an agent's are.
    {
        let mut tasks = run.tasks.lock().await;
        if daemon.live.is_tool_run(&run).await {
            let waiter = {
                let daemon = Arc::clone(daemon);
                let run = Arc::clone(&run);
                tokio::spawn(async move {
                    let ended = run.handle.wait().await;
                    run.end_as(End::Unexpected(ended.reason())).await;
                    stop::end_tool(daemon, run);
                })
            };
            tasks.push(waiter.abort_handle());
            tasks.push(tokio::spawn(idle::idle_tool(Arc::clone(daemon), Arc::clone(&run))).abort_handle());
        }
    }
    Ok(run)
}

/// A start's refusal of a tool whose server's name folds to nothing.
pub(super) fn unnamed(name: &str) -> String {
    format!("the tool's server names itself `{name}`, which holds no letter or digit to name its tools by")
}

/// Why the other daemon's connect did not connect, in a start's words:
/// the daemon's own answers named, and this end's failures as they
/// say themselves.
fn connect_failed(error: &tools_connect::ExecuteError) -> String {
    match error {
        tools_connect::ExecuteError::NotFound => "the daemon named has no such tool".to_string(),
        tools_connect::ExecuteError::Forbidden => "the daemon named does not allow this daemon to connect to the tool".to_string(),
        tools_connect::ExecuteError::Daemon(error) => format!("the daemon named could not serve the tool: {}", error.0),
        error => format!("the connect on the daemon named failed: {error}"),
    }
}
