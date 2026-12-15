//! What is live for one running container.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::tools::connect::client::execute::{End as ConnectEnd, ExecuteHandle as ConnectHandle};
use diverge_sdk::daemon::agent_log::Identity;
use diverge_sdk::daemon::reference;
use diverge_sdk::provider::endpoints::containers::agents::run::client::execute::ExecuteHandle as AgentHandle;
use diverge_sdk::provider::endpoints::containers::tools::run::client::execute::{ExecuteHandle as ToolContainerHandle, McpNotificationsStream};
use diverge_sdk::provider::endpoints::containers::client::{UnaryError, WaitError};
use diverge_sdk::shared::containers::fuse::Kind;
use diverge_sdk::shared::containers::fuse_mount;
use diverge_sdk::shared::mcp::attest;
use diverge_sdk::shared::mcp::attestation;
use bytes::Bytes;
use futures_util::{Stream, StreamExt as _};
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ListResourcesResult, ListToolsResult, MetaObject, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResult,
};
use tokio::sync::{Mutex, oneshot, watch};
use tokio::task::AbortHandle;

use super::fuse::Mounts;
use super::lifecycle::{End, RunLog};
use super::mcp::{Context, Served};
use super::{ConnectionId, Frames, Guard, Holding, Holds, Inflight, Key, ToolKey, Use};
use crate::content::Pieces;
use crate::daemon::Daemon;
use crate::store::AgentId;

/// A running agent: the scope held on its provider, whether a loop
/// runs in it, what is in flight for it, when it was last used, what
/// it mounts, the tools it is served, and the messages in flight.
pub struct AgentRun {
    /// The record.
    pub id: AgentId,
    /// The agent as the daemon attests it under `_meta`, on every call
    /// it sends outward and every chunk it says: the caller of the
    /// agent kind — template, index, name — with the image it was
    /// made from.
    pub attestation: attestation::Caller,
    /// The agent as a sender and a maker.
    pub sender: Creator,
    /// The provider it runs on.
    pub provider: Identity,
    /// The container's id there.
    pub container: String,
    /// The run scope: every channel into the container, and its end.
    pub handle: AgentHandle,
    /// Whether a loop runs in it now, as the proxy's two words say.
    pub loop_active: watch::Sender<bool>,
    /// How many `inactive`s the run's pump has read: one more at each,
    /// counted before the messages are swept. What tells a message
    /// marked delivered whether a loop has ended since it was taken:
    /// rule 5 of [`Message`].
    pub inactives: watch::Sender<u64>,
    /// The MCP exchanges in flight for it: those its own container
    /// asked for, counted by its answerer, and no other — one run as
    /// it on an `agents connect` scope is not counted here. The other
    /// thing that makes it active.
    pub inflight: Arc<Inflight>,
    /// The uses in progress on it — a filetree watch, a download, an
    /// upload, a transfer, a command, a terminal,
    /// an `agents connect` scope open on it,
    /// and a tool of its own that mounts its files, for as
    /// long as that tool's run is up — each holding the run up for its
    /// length, as `inflight` does, but no work: they make it neither
    /// active nor busy. What the idle clock waits on, beside
    /// `inflight`.
    pub files: Arc<Inflight>,
    /// The scopes its own program has open on its daemon connections,
    /// counted by its answerer: each holds the run up for its life,
    /// as a use does, and makes it neither active nor busy.
    pub scopes: Arc<Inflight>,
    /// When it was last used; what the idle clock runs from.
    pub touched: watch::Sender<Instant>,
    /// What it mounts, served by the daemon.
    pub mounts: Arc<Mounts>,
    /// Every volume its record names in its mounts: held while it
    /// runs.
    pub volumes: Vec<reference::Volume>,
    /// The tools it is served: attached ones and its dependencies.
    pub served: Arc<Mutex<Served>>,
    /// The hold it has on every tool it is served, while it is in
    /// setup past its registration, has a message on its way or is
    /// active, and its setup's count: made with the start, and shared
    /// with its answerer, since the hold begins at the registration,
    /// before the run is made — see [`Holding`].
    pub holding: Arc<Holding>,
    /// The setup's count of a start made for a message, from the
    /// start's end until the agent's outbox pump has entered `pending`
    /// for the message, which takes it: so the tools the setup
    /// deployed are held from the registration to the loop with no
    /// moment between. `None` for a start made for anything else,
    /// whose setup's count is dropped at the start's end.
    pub arrival: Mutex<Option<Guard>>,
    /// The messages enqueued and not yet swept, by key, with who sent
    /// each: what a user part is logged as. See [`Message`] for when
    /// one leaves.
    pub messages: Arc<Mutex<HashMap<String, Message>>>,
    /// The messages on their way into the run: entered by the agent's
    /// outbox pump each turn, once it has the run and before it
    /// sends to it, and left when every request of that turn is
    /// answered; and entered once more for each message taken, until
    /// the message is echoed — rule 5 of [`Message`]. Several turns
    /// may hold it at once — see [`message`](super::message). What
    /// the idle clock waits on, and one of the three things the agent
    /// holds its tools by.
    pub pending: Arc<Inflight>,
    /// Whether the daemon is ending the run, under one lock for the
    /// idle clock's last look and the outbox pump's: see [`Gate`].
    pub gate: Mutex<Gate>,
    /// The index the next enqueue on the run's scope takes: `0` at the
    /// start, one more for each, chat batches and structured decisions
    /// alike. See [`next_index`](Self::next_index).
    pub index: Mutex<u64>,
    /// The ids the log gives structured decisions and their responses,
    /// as far as this run has read them: `None` until the first is
    /// written, when they are read back from the log. See
    /// [`Decisions`].
    pub decisions: Mutex<Option<Decisions>>,
    /// The tasks that are the run's: the pump and the idle clock.
    pub tasks: Mutex<Vec<AbortHandle>>,
    /// Taken for the length of one edit of the record while it runs:
    /// two editors adding mounts are served one after the other.
    pub edits: Mutex<()>,
    /// The run's number, fresh from the daemon: what its log's
    /// lifecycle is kept under — see [`lifecycle`](super::lifecycle).
    pub epoch: u64,
    /// Its log, live, taken when it started: every lifecycle item of
    /// the run is kept through this one.
    pub log: Arc<RunLog>,
    /// How the run is ending, once whoever ends it first has said: what
    /// its `undeployed` carries. See [`End`].
    pub ending: Mutex<Option<End>>,
    /// Whether the run is gone: `true` once, when it has been taken
    /// down whole — forgotten as live, and everything
    /// [`ended_agent`](super::ended_agent) does after done. What the
    /// agent's outbox pump waits for before it starts the next run:
    /// see [`gone`](Self::gone).
    pub ended: watch::Sender<bool>,
}

/// Whether an agent's run takes messages still: what the idle
/// clock's last look and the outbox pump's look at the run are served
/// one after the other under.
#[derive(Debug)]
pub struct Gate {
    /// Whether the daemon is ending the run with messages to keep
    /// from it: set once, under the gate's lock, and never unset — by
    /// the idle clock in its last look ([`idle`](super::idle)), and
    /// for a run whose mount was lost
    /// ([`lost_agent`](super::lost_agent)). A run so marked is
    /// sent nothing: its messages wait for the next run.
    pub ending: bool,
}

/// One message enqueued on an agent's run, as its `messages` keep it.
/// The rules, so the map holds only what can still be named — and so
/// an entry's leaving, with `echo` never said, is the message never
/// echoed, which a watched message is answered by: see rule 4.
///
/// 1. **Kept from the enqueue.** An entry is made when the message is
///    taken into a batch, before the batch goes out.
/// 2. **An undelivered one leaves at its fate.** A fate other than
///    delivered — an error — removes the entry, as its batch is
///    answered.
/// 3. **A delivered one leaves two inactives on.** A delivered entry is
///    marked so; every user part of a message arrives inside the loop
///    that took it, before that loop's `inactive`, but the pump may
///    still be reading the loop before when the mark lands. So the
///    pump, at every `inactive`, removes each delivered entry it marked
///    at an earlier one, and marks the delivered rest: an entry leaves
///    at the latest one loop after the loop that took it.
/// 4. **The echo is said once, and an entry gone unsaid never is.**
///    The run's pump says `echo` — the `logs_index` of the item —
///    as it keeps the first item under the message's key: a chat
///    message's first user part, a structured decision's own item.
///    An entry that leaves first — by rule 2, by rule 3, or with the
///    run, whose end empties the map — drops it unsaid, and the
///    message is echoed no more: an item under a key the map does not
///    hold is kept as any other chunk, with no sender — and, a user
///    part, with no key either, as one that came with none is: a key
///    is kept only beside the sender it found.
/// 5. **It is on its way until it is echoed.** Each entry counts once
///    in the run's `pending` — `arriving` — from the moment it is
///    made. A message's fate is said on one stream and its loop's
///    beginning on another, in no order the daemon can go by, so the
///    turn's own count may be let go before the daemon has heard the
///    loop the message started begin; the echo is on the stream the
///    loop's beginning is on, after it. So the count is let go when
///    the echo is taken, by which time the agent is active; or, for a
///    program that echoes nothing, once the message is delivered and
///    an `inactive` has been read since it was taken — at that
///    `inactive` where the message was marked delivered first, and at
///    the mark where the `inactive` was read first, which `inactives`
///    tells; or with the entry, however it leaves. So an echoed
///    message holds the agent's tools from the moment it is taken to
///    its loop with no moment between, and no message holds them past
///    the end of a loop it could have been taken by.
#[derive(Debug)]
pub struct Message {
    /// Who sent it.
    pub sender: Creator,
    /// Whether it was delivered — the agent's program has it: rule 3.
    pub delivered: bool,
    /// Whether an `inactive` has passed since it was delivered: rule 3.
    pub swept: bool,
    /// Where its echo is said, until it is: rule 4.
    pub echo: Option<oneshot::Sender<u64>>,
    /// Its count in the run's `pending`, until it is echoed: rule 5.
    pub arriving: Option<Guard>,
    /// The run's `inactives` when the entry was made: rule 5.
    pub inactives: u64,
}

impl Message {
    /// A message just enqueued — rule 1 — on its way from now:
    /// `arriving` is its count in the run's `pending`, and `inactives`
    /// the run's count of them as of now, rule 5.
    pub fn new(sender: Creator, echo: oneshot::Sender<u64>, arriving: Guard, inactives: u64) -> Self {
        Message { sender, delivered: false, swept: false, echo: Some(echo), arriving: Some(arriving), inactives }
    }

    /// The message was delivered: rule 3's mark, and by rule 5 on its
    /// way no more where an `inactive` has been read since it was
    /// taken — `inactives` being the run's count now.
    pub fn delivered(&mut self, inactives: u64) {
        self.delivered = true;
        if inactives > self.inactives {
            self.arriving = None;
        }
    }
}

/// Where the numbering of an agent's structured decisions stands in
/// its log: what the rules of
/// [`UserStructuredDecisions`](diverge_sdk::daemon::agent_log::UserStructuredDecisions)
/// need to give the next one its id.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Decisions {
    /// The highest id any decision or response in the log has, or
    /// `None` where none has one.
    pub highest: Option<u64>,
    /// The id of the latest decision, while no response has taken it.
    pub open: Option<u64>,
}

impl Decisions {
    /// One more than the highest id, `0` where there is none: taken,
    /// and now the highest.
    fn fresh(&mut self) -> u64 {
        let id = self.highest.map_or(0, |highest| highest + 1);
        self.highest = Some(id);
        id
    }

    /// Rule 1: a decision's id, which the next response takes.
    pub fn decision(&mut self) -> u64 {
        let id = self.fresh();
        self.open = Some(id);
        id
    }

    /// Rules 2 and 3: a response's id — the open decision's, taken, or
    /// a fresh one.
    pub fn response(&mut self) -> u64 {
        match self.open.take() {
            Some(id) => id,
            None => self.fresh(),
        }
    }
}

impl AgentRun {
    /// The index the next enqueue takes, and the counter moved past it.
    /// Only the agent's outbox pump asks, one request at a time and in
    /// the order the messages were admitted, so the indexes are that
    /// order — which is what orders them at the container's proxy, since
    /// the pump waits for no answer before it sends the next.
    pub async fn next_index(&self) -> u64 {
        let mut index = self.index.lock().await;
        let taken = *index;
        *index += 1;
        taken
    }
    /// Rule 3 of [`Message`], at an `inactive`: every delivered entry
    /// marked at an earlier one removed, and the delivered rest marked
    /// — and, by rule 5, on their way no more.
    pub async fn sweep_messages(&self) {
        let mut messages = self.messages.lock().await;
        messages.retain(|_, message| !(message.delivered && message.swept));
        for message in messages.values_mut() {
            if message.delivered {
                message.swept = true;
                message.arriving = None;
            }
        }
    }

    /// Whether the agent holds the tools it is served now: it is in
    /// setup past its registration, a message is on its way into it,
    /// or it is active — rule 1 of [`Holding`]. Exactly those three.
    pub fn holds_tools(&self) -> bool {
        self.holding.setup.is_busy() || self.pending.is_busy() || self.is_active()
    }

    /// The container was used: the idle clock starts over.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }

    /// Say how the run is ending, unless someone has already: the first
    /// word stands.
    pub async fn end_as(&self, end: End) {
        let mut ending = self.ending.lock().await;
        if ending.is_none() {
            *ending = Some(end);
        }
    }

    /// How the run is ending, as said; an end nobody told is expected.
    pub async fn end(&self) -> End {
        self.ending.lock().await.unwrap_or(End::Expected)
    }

    /// Wait until the run is gone (see `ended`): at once for one that
    /// is. The sender is the run's own, so the wait ends only on the
    /// word.
    pub async fn gone(&self) {
        let mut ended = self.ended.subscribe();
        let _ = ended.wait_for(|ended| *ended).await;
    }

    /// One file use begins on the run (see `files`): it holds the run
    /// up until the last clone is dropped, which touches it.
    pub fn file_use(&self) -> Arc<Use> {
        Arc::new(self.files.enter_use(self.touched.clone()))
    }

    /// Whether the agent is active now: a loop runs in it, or an MCP
    /// exchange its own container asked for is in flight. Exactly
    /// those two, and nothing else: no use of its container, and no
    /// exchange run as it on an `agents connect` scope.
    pub fn is_active(&self) -> bool {
        *self.loop_active.borrow() || self.inflight.is_busy()
    }

    /// The merge's context for the agent: its tools, its caller and
    /// its sender — what its own container's exchanges are answered
    /// with, and what an exchange run as the agent is answered with —
    /// deploying a served tool that its own exchange finds down as
    /// the agent active does; an exchange run as the agent sets the
    /// cause its own.
    pub fn context(&self, daemon: &Arc<Daemon>) -> Context {
        Context {
            daemon: Arc::clone(daemon),
            user: Key::Agent(self.id),
            caller: Some(self.attestation.clone()),
            sender: self.sender.clone(),
            served: Arc::clone(&self.served),
            cause: diverge_sdk::daemon::lifecycle::Cause::AgentActive,
        }
    }
}

/// The scope held on a tool: its own container's run on a provider,
/// or the connect scope held on another daemon.
pub enum ToolHandle {
    /// A created tool's container, run by the daemon.
    Run(ToolContainerHandle),
    /// A remote tool, served by another daemon over the daemon
    /// connection: its MCP exchanges, and nothing else.
    Connected(ConnectHandle),
}

/// The one sentence every file operation on a remote tool answers
/// with: a remote tool's container is another daemon's, and its
/// files are there.
pub const CONNECTED_FILES: &str = "the tool is another daemon's: its files are there";

impl ToolHandle {
    /// The tool's MCP tools, on `session`'s MCP session. A connected
    /// tool's session is the far daemon's to name, by this daemon's
    /// identity: see [`session`](diverge_sdk::shared::mcp::session).
    pub async fn list_tools(&self, session: &attestation::Caller, params: Option<PaginatedRequestParams>) -> Result<ListToolsResult, AskError> {
        match self {
            ToolHandle::Run(handle) => handle.list_tools(session, params).await.map_err(AskError::of),
            ToolHandle::Connected(handle) => handle.list_tools(params).await.map_err(AskError::of),
        }
    }

    /// The tool's MCP resources, on `session`'s MCP session.
    pub async fn list_resources(&self, session: &attestation::Caller, params: Option<PaginatedRequestParams>) -> Result<ListResourcesResult, AskError> {
        match self {
            ToolHandle::Run(handle) => handle.list_resources(session, params).await.map_err(AskError::of),
            ToolHandle::Connected(handle) => handle.list_resources(params).await.map_err(AskError::of),
        }
    }

    /// One call, by the name the tool itself knows, on `session`'s
    /// MCP session.
    pub async fn call_tool(&self, session: &attestation::Caller, params: CallToolRequestParams) -> Result<CallToolResult, AskError> {
        match self {
            ToolHandle::Run(handle) => handle.call_tool(session, params).await.map_err(AskError::of),
            ToolHandle::Connected(handle) => handle.call_tool(params).await.map_err(AskError::of),
        }
    }

    /// One resource read, on `session`'s MCP session.
    pub async fn read_resource(&self, session: &attestation::Caller, params: ReadResourceRequestParams) -> Result<ReadResourceResult, AskError> {
        match self {
            ToolHandle::Run(handle) => handle.read_resource(session, params).await.map_err(AskError::of),
            ToolHandle::Connected(handle) => handle.read_resource(params).await.map_err(AskError::of),
        }
    }

    /// What the tool sends on `session`'s MCP session, for as long as
    /// the scope lives.
    pub async fn notifications(&self, session: &attestation::Caller) -> Result<McpNotificationsStream, String> {
        match self {
            ToolHandle::Run(handle) => handle.notifications(session).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(handle) => handle.notifications().await.map_err(|error| error.to_string()),
        }
    }

    /// `session`'s MCP session, closed in the tool: the provider's
    /// relay of the proxy's `Closed`, waited for. The rules:
    ///
    /// 1. A created tool's session is closed in its container's proxy,
    ///    which answers `Closed` for a session not open as well.
    /// 2. A remote tool's session is the far daemon's, which closes
    ///    it when this daemon's connect scope ends: nothing is sent,
    ///    and the answer is `Ok`.
    /// 3. The run's scope ending before the answer is
    ///    [`Interrupted`](AskError::Interrupted): the session ended
    ///    with the container.
    pub async fn close_session(&self, session: &attestation::Caller) -> Result<(), AskError> {
        match self {
            ToolHandle::Run(handle) => handle.close_session(session).await.map_err(AskError::of),
            ToolHandle::Connected(_) => Ok(()),
        }
    }

    /// One more file or directory the daemon serves, mounted into the
    /// running container at `container_path` under `id`: the
    /// provider's one answer, waited for. A remote tool's container
    /// is another daemon's: [`CONNECTED_FILES`].
    pub async fn fuse_mount(&self, container_path: Vec<String>, id: String, kind: Kind) -> Result<fuse_mount::response::Frame, String> {
        match self {
            ToolHandle::Run(handle) => handle.fuse_mount(container_path, id, kind).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// The container's tree, watched. A remote tool's is on the
    /// other daemon: [`CONNECTED_FILES`].
    pub async fn filetree(&self) -> Result<Frames, String> {
        match self {
            ToolHandle::Run(handle) => {
                let stream = handle.filetree().await.map_err(|error| error.to_string())?;
                // The channel closing with no finish is the run's scope
                // ending — the container stopped — which ends a watch
                // as the run over, not as a failure.
                let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
                Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
            }
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// One command run in the container, its stream; as
    /// [`Opened::exec`](super::Opened::exec). A remote tool's runs on
    /// the other daemon: [`CONNECTED_FILES`].
    pub async fn exec(&self, command: diverge_sdk::shared::containers::exec::request::Request) -> Result<super::ExecFrames, String> {
        match self {
            ToolHandle::Run(handle) => {
                let stream = handle.exec(command).await.map_err(|error| error.to_string())?;
                let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
                Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
            }
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// A terminal started in the container; as
    /// [`Opened::terminal_open`](super::Opened::terminal_open). A
    /// remote tool's is on the other daemon: [`CONNECTED_FILES`].
    pub async fn terminal_open(&self, size: diverge_sdk::shared::containers::terminal::open::Open) -> Result<u32, String> {
        match self {
            ToolHandle::Run(handle) => handle.terminal_open(size).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// A held terminal's output; as
    /// [`Opened::terminal_attach`](super::Opened::terminal_attach).
    pub async fn terminal_attach(&self, id: u32) -> Result<super::TerminalFrames, String> {
        match self {
            ToolHandle::Run(handle) => {
                let stream = handle.terminal_attach(id).await.map_err(|error| error.to_string())?;
                let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
                Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
            }
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// Bytes written to a held terminal's stdin.
    pub async fn terminal_stdin(&self, id: u32, bytes: Vec<u8>) -> Result<(), String> {
        match self {
            ToolHandle::Run(handle) => handle.terminal_stdin(id, bytes).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// A held terminal's size set.
    pub async fn terminal_resize(&self, id: u32, size: diverge_sdk::shared::containers::terminal::open::Open) -> Result<(), String> {
        match self {
            ToolHandle::Run(handle) => handle.terminal_resize(id, size.cols, size.rows).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// A held terminal's shell killed, and the terminal forgotten.
    pub async fn terminal_close(&self, id: u32) -> Result<(), String> {
        match self {
            ToolHandle::Run(handle) => handle.terminal_close(id).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// How much memory the container is using, as its provider
    /// answers. A remote tool's container is the other daemon's,
    /// which is asked by a request of its own and never through this.
    pub async fn memory_usage(&self) -> Result<diverge_sdk::shared::containers::usage::response::Frame, String> {
        match self {
            ToolHandle::Run(handle) => handle.memory_usage().await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// How much of its own disk the container is using, as its
    /// provider answers: as [`memory_usage`](Self::memory_usage).
    pub async fn disk_usage(&self) -> Result<diverge_sdk::shared::containers::usage::response::Frame, String> {
        match self {
            ToolHandle::Run(handle) => handle.disk_usage().await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// One HTTP request through `door` to the program — its frontend
    /// or its API; as [`Opened::door`](super::Opened::door). A
    /// remote tool's is on the other daemon: [`CONNECTED_FILES`].
    pub async fn door<S>(&self, door: super::Door, head: diverge_sdk::shared::containers::frontend::request::Head, body: S) -> Result<(super::DoorFrames, u32), String>
    where
        S: Stream<Item = Result<Bytes, std::convert::Infallible>> + Send + 'static,
    {
        match self {
            ToolHandle::Run(handle) => {
                let (stream, write_id) = match door {
                    super::Door::Frontend => handle.frontend(head, body).await,
                    super::Door::Api => handle.api(head, body).await,
                }
                .map_err(|error| error.to_string())?;
                let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
                Ok((Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))), write_id))
            }
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// Take back the body of a request through a door, asked for or
    /// not.
    pub async fn forget(&self, write_id: u32) {
        if let ToolHandle::Run(handle) = self {
            handle.forget(write_id).await;
        }
    }

    /// One file read out of the container. A remote tool's is on
    /// the other daemon: [`CONNECTED_FILES`].
    pub async fn read(&self, path: Vec<String>) -> Result<Pieces, String> {
        match self {
            ToolHandle::Run(handle) => {
                let stream = handle.read(path).await.map_err(|error| error.to_string())?;
                Ok(Box::pin(stream.map(|piece| piece.map_err(|error| error.to_string()))))
            }
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// One file written into the container, replaced whole. A
    /// remote tool's is on the other daemon: [`CONNECTED_FILES`].
    pub async fn write<S, E>(&self, path: Vec<String>, content: S) -> Result<(), String>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: std::fmt::Display + Send + 'static,
    {
        match self {
            ToolHandle::Run(handle) => handle.write(path, content).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// One file copied into the container under `id` on the same
    /// provider. A remote tool's is on the other daemon:
    /// [`CONNECTED_FILES`].
    pub async fn transfer(&self, path: Vec<String>, id: String, destination: Vec<String>) -> Result<(), String> {
        match self {
            ToolHandle::Run(handle) => handle.transfer(path, id, destination).await.map_err(|error| error.to_string()),
            ToolHandle::Connected(_) => Err(CONNECTED_FILES.to_string()),
        }
    }

    /// End it: the container stopped, or the connection to the other
    /// daemon's tool let go.
    pub async fn stop(&self) {
        let _ = match self {
            ToolHandle::Run(handle) => handle.cancel().await,
            ToolHandle::Connected(handle) => handle.disconnect().await,
        };
    }

    /// Wait for its end, however it comes: how it ended, as an
    /// unexpected end would be told — the provider finishing it, the
    /// connection going, or its stream failing, and why.
    pub async fn wait(&self) -> Ended {
        match self {
            ToolHandle::Run(handle) => match handle.ended().await {
                Ok(()) => Ended::Finished,
                Err(WaitError::Closed) => Ended::Closed,
                Err(error) => Ended::Failed(error.to_string()),
            },
            ToolHandle::Connected(handle) => match handle.wait().await {
                ConnectEnd::Finished => Ended::Finished,
                ConnectEnd::Closed => Ended::Closed,
            },
        }
    }
}

/// How a run's scope ended, as the daemon heard it: what an end nobody
/// asked for is told as — see [`Ended::reason`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// The scope finished: the provider, or the far daemon, ended it.
    Finished,
    /// The connection the scope rode ended first.
    Closed,
    /// The scope's stream failed, in these words.
    Failed(String),
}

impl Ended {
    /// The reason an end nobody asked for carries: the connection
    /// gone is the provider lost, a finish the run exited, a failure
    /// failed.
    pub fn reason(&self) -> diverge_sdk::daemon::lifecycle::Reason {
        use diverge_sdk::daemon::lifecycle::Reason;
        match self {
            Ended::Finished => Reason::Exited,
            Ended::Closed => Reason::ProviderLost,
            Ended::Failed(_) => Reason::Failed,
        }
    }
}

/// Why an ask into a tool got no answer of the tool's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskError {
    /// The run's scope, or the connection under it, ended before the
    /// tool answered: the ask was interrupted, and the run's
    /// `undeployed` says why.
    Interrupted,
    /// Anything else, in the daemon's words.
    Other(String),
}

impl AskError {
    /// A unary exchange's failure, told apart: the channel closing or
    /// finishing with no answer is the run going down under it.
    fn of<A: diverge_sdk::provider::endpoints::containers::client::Answered>(error: UnaryError<A>) -> AskError
    where
        UnaryError<A>: std::fmt::Display,
    {
        match error {
            UnaryError::Closed | UnaryError::Unanswered => AskError::Interrupted,
            error => AskError::Other(error.to_string()),
        }
    }

    /// The MCP error a caller is answered with: an interrupted ask
    /// says so under `data`, with the run's reason when it is known.
    pub fn to_error_data(&self, reason: Option<diverge_sdk::daemon::lifecycle::Reason>) -> rmcp::model::ErrorData {
        match self {
            AskError::Interrupted => {
                let mut data = serde_json::json!({ "interrupted": true });
                if let Some(reason) = reason {
                    data["reason"] = serde_json::to_value(reason).unwrap_or(serde_json::Value::Null);
                }
                rmcp::model::ErrorData::internal_error("the tool's run ended before it answered", Some(data))
            }
            AskError::Other(error) => rmcp::model::ErrorData::internal_error(error.clone(), None),
        }
    }
}

impl std::fmt::Display for AskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AskError::Interrupted => f.write_str("the tool's run ended before it answered"),
            AskError::Other(error) => f.write_str(error),
        }
    }
}

/// A running tool: the scope held on it, what holds it up — see
/// [`idle_tool`](super::idle_tool), which states every hold — and
/// what it mounts: a tool's container, or the connect this daemon
/// holds on a remote tool.
pub struct ToolRun {
    /// The tool's row.
    pub id: ToolKey,
    /// The tool as the daemon attests it under `_meta`, on everything
    /// its server answers: created, connected or dependency, each with
    /// the image and the template it was made from — a connected
    /// tool's as the daemon that runs it told on the connect.
    pub attestation: attestation::Tool,
    /// The tool as a sender and a maker.
    pub sender: Creator,
    /// The name its MCP server gives itself, folded: its
    /// `serverInfo.name` as its run's id told it — a remote tool's
    /// as the other daemon's connect told it — through
    /// [`fold`](diverge_sdk::shared::mcp::prefix::fold). What an agent
    /// it is served to has its tools named under: see
    /// [`prefix`](super::mcp::prefix). Never empty on a run that is
    /// live: a start whose server's name folds to nothing is undone.
    pub name: String,
    /// The provider it runs on, or the daemon connection to its daemon
    /// goes through.
    pub provider: Identity,
    /// The container's id, for a container the daemon runs.
    pub container: Option<String>,
    /// The scope.
    pub handle: ToolHandle,
    /// Whether the tool is an eager tool: a tool on record whose template's
    /// mode is, or a tool whose template is. An eager tool is
    /// held, beside everything that holds any tool, by its
    /// attachments, and started again while they hold it.
    pub eager: bool,
    /// The connect scopes other daemons hold on it now: each a real
    /// connection, holding the run up for the scope's life.
    pub connections: Mutex<HashSet<ConnectionId>>,
    /// Whether a connect scope holds it now: `true` while
    /// `connections` is not empty, kept in step under their lock. One
    /// of the holds the idle clock waits on.
    pub held: watch::Sender<bool>,
    /// What holds it from outside the run: the agents it is served to
    /// that hold their tools now, and an eager tool's attachments — the tool's one
    /// [`Holds`], which outlives the run.
    pub holds: Arc<Holds>,
    /// The scopes its own program has open on its daemon connections,
    /// each holding the run up from its opening to its end: counted
    /// by the run's answerer, which serves those connections — see
    /// [`client`](crate::serve::client).
    pub scopes: Arc<Inflight>,
    /// The use it holds on its agent's run, where it mounts its
    /// agent's files: taken when the run is made and let go when it is
    /// down, so the agent's container is up for as long as this one
    /// is. `None` for a tool that mounts nothing of an agent's.
    pub agent: Mutex<Option<Use>>,
    /// The MCP exchanges in flight into it — an agent's ask, a connect
    /// scope's — each a real use, holding the run up until it is
    /// answered, however it ends. What a detach mid-call leaves
    /// standing: the call is answered still.
    pub inflight: Arc<Inflight>,
    /// The uses in progress on it — a filetree watch, a download, an
    /// upload, a transfer, a command, a terminal, a frontend request,
    /// an API request —
    /// each holding the run up for its length, as `inflight` does, but
    /// no work: they make it neither active nor busy.
    pub files: Arc<Inflight>,
    /// When it was last used.
    pub touched: watch::Sender<Instant>,
    /// What it mounts, served by the daemon.
    pub mounts: Arc<Mounts>,
    /// Every volume its record names in its mounts: held while it
    /// runs.
    pub volumes: Vec<reference::Volume>,
    /// Whether the run has ended: `true` once, when it has, which every
    /// connect scope on the tool waits for.
    pub ended: watch::Sender<bool>,
    /// Taken for the length of one edit of the record while it runs:
    /// two editors adding mounts are served one after the other.
    pub edits: Mutex<()>,
    /// The tasks that are the run's: the pump — a remote tool's
    /// waiter — and the idle clock.
    pub tasks: Mutex<Vec<AbortHandle>>,
    /// The callers' MCP sessions the tool has been asked on, by
    /// [`key`](diverge_sdk::shared::mcp::session::key), each with the
    /// reader that keeps its notifications on the tool's log from its
    /// first use, as [`tool_log::session`](crate::containers::tool_log::session)
    /// states; a session leaves with its connect scope, its agent, or
    /// the run.
    pub sessions: Mutex<HashMap<String, AbortHandle>>,
    /// The run's number, fresh from the daemon: what its log's
    /// lifecycle is kept under — see [`lifecycle`](super::lifecycle).
    pub epoch: u64,
    /// Its log, live, taken when it started: every lifecycle item of
    /// the run is kept through this one.
    pub log: Arc<RunLog>,
    /// How the run is ending, once whoever ends it first has said: what
    /// its `undeployed` carries. See [`End`].
    pub ending: Mutex<Option<End>>,
}

impl ToolRun {
    /// The container was used.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }

    /// Say how the run is ending, unless someone has already: the first
    /// word stands.
    pub async fn end_as(&self, end: End) {
        let mut ending = self.ending.lock().await;
        if ending.is_none() {
            *ending = Some(end);
        }
    }

    /// How the run is ending, as said; an end nobody told is expected.
    pub async fn end(&self) -> End {
        self.ending.lock().await.unwrap_or(End::Expected)
    }

    /// One file use begins on the run (see `files`): it holds the run
    /// up until the last clone is dropped, which touches it.
    pub fn file_use(&self) -> Arc<Use> {
        Arc::new(self.files.enter_use(self.touched.clone()))
    }

    /// Attest `meta` as this tool's: the daemon's own word on
    /// everything the tool answers — every result, resource, tool and
    /// notification — whichever daemon runs it. A remote tool's
    /// answers arrive stamped by the daemon that runs it, and that
    /// stamp is replaced, not trusted.
    pub fn attest(&self, meta: &mut MetaObject) {
        attest(meta, &self.attestation);
    }
}
