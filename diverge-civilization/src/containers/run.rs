//! What is live for one running container.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::provider::endpoints::containers::agents::run::client::execute::ExecuteHandle as AgentHandle;
use diverge_sdk::provider::endpoints::containers::tools::run::client::execute::{ExecuteHandle as ToolContainerHandle, McpNotificationsStream};
use diverge_sdk::provider::endpoints::containers::client::{UnaryError, WaitError};
use diverge_sdk::shared::containers::authorizer;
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

use super::lifecycle::{End, RunLog};
use super::mcp::{Context, Served};
use super::{CallerStamp, Stamp, ToolStamp, Frames, Guard, Holding, Holds, Inflight, Key, ToolKey, Use};
use crate::content::Pieces;
use crate::civilization::Civilization;
use crate::store::AgentId;

/// A running agent: the scope held on its provider, whether a loop
/// runs in it, what is in flight for it, when it was last used, the tools it is served, and the messages in flight.
pub struct AgentRun {
    /// The record.
    pub id: AgentId,
    /// What the agent is attested as, on every call it sends outward
    /// and every chunk it says, and recorded as, as a sender and a
    /// maker.
    pub stamp: CallerStamp,
    /// The provider it runs on.
    pub provider: Identity,
    /// Which of the civilization's connections to that provider its run
    /// scope is on, by the number its pool gave the connection: what
    /// tells the runs a closed connection takes with it. It holds
    /// nothing of the connection.
    pub connection: u64,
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
    /// an `agents connect` scope open on it — each holding the run up for its
    /// length, as `inflight` does, but no work: they make it neither
    /// active nor busy. What the idle clock waits on, beside
    /// `inflight`.
    pub files: Arc<Inflight>,
    /// The scopes its own program has open on its civilization connections,
    /// counted by its answerer: each holds the run up for its life,
    /// as a use does, and makes it neither active nor busy.
    pub scopes: Arc<Inflight>,
    /// When it was last used; what the idle clock runs from.
    pub touched: watch::Sender<Instant>,
    /// The tools it is served: its template's, and those attached to it.
    pub served: Arc<Mutex<Served>>,
    /// The hold it has on every tool it is served, while it is in
    /// setup, has a message on its way or is active, and its setup's
    /// count: made with the start, since the hold begins before the run
    /// is made — see [`Holding`].
    pub holding: Arc<Holding>,
    /// The setup's count of a start made for a message, from the
    /// start's end until the agent's outbox pump has entered `pending`
    /// for the message, which takes it: so the tools the setup
    /// deployed are held from the setup to the loop with no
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
    /// Whether the civilization is ending the run, under one lock for the
    /// idle clock's last look and the outbox pump's: see [`Gate`].
    pub gate: Mutex<Gate>,
    /// The index the next enqueue on the run's scope takes: `0` at the
    /// start, one more for each, chat batches and structured decisions
    /// alike. See [`next_index`](Self::next_index).
    pub index: Mutex<u64>,
    /// The ids the log gives structured decisions and their responses,
    /// as far as this run has read them: `None` until the first is
    /// written, when the highest is read from the log. See
    /// [`Decisions`].
    pub decisions: Mutex<Option<Decisions>>,
    /// The tasks that are the run's: the pump and the idle clock.
    pub tasks: Mutex<Vec<AbortHandle>>,
    /// The run's number, fresh from the civilization: what its log's
    /// lifecycle is kept under — see [`lifecycle`](super::lifecycle).
    pub epoch: u64,
    /// Its log, live, taken when it started: every lifecycle item of
    /// the run is kept through this one.
    pub log: Arc<RunLog<AgentId>>,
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
    /// Whether the civilization is ending the run with messages to keep
    /// from it: set once, under the gate's lock, and never unset — by
    /// the idle clock in its last look ([`idle`](super::idle)). A run so marked is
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
///    beginning on another, in no order the civilization can go by, so the
///    turn's own count may be let go before the civilization has heard the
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
/// [`UserStructuredDecisions`](diverge_sdk::civilization::agent_log::UserStructuredDecisions)
/// need to give the next one its id.
///
/// Its `stretch` is which stretch of the run's work an item is kept in,
/// as [`note_within`](super::lifecycle::note_within) says it, or `None`
/// where the run is deployed no more. A decision is open only in its own:
/// asked in one and answered in another, it is not answered, and one
/// asked in none is open to nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Decisions {
    /// The highest id any decision or response in the log has or,
    /// deleted, had, or `None` where none ever was.
    highest: Option<u64>,
    /// The stretch the open decisions were asked in.
    stretch: Option<u64>,
    /// Every decision of the stretch no response has taken, its id by
    /// its key.
    open: HashMap<String, u64>,
}

impl Decisions {
    /// The numbering of a run that has asked nothing yet, in a log whose
    /// highest id is or was `highest`. None is open: what an earlier run
    /// was asked was asked in a stretch that is over.
    pub fn new(highest: Option<u64>) -> Self {
        Decisions { highest, ..Decisions::default() }
    }

    /// The open decisions are `stretch`'s from here: those of any other
    /// are open no more.
    fn within(&mut self, stretch: Option<u64>) {
        if stretch.is_none() || self.stretch != stretch {
            self.open.clear();
            self.stretch = stretch;
        }
    }

    /// One more than the highest id, `0` where there is none: taken,
    /// and now the highest.
    fn fresh(&mut self) -> u64 {
        let id = self.highest.map_or(0, |highest| highest + 1);
        self.highest = Some(id);
        id
    }

    /// Rule 1: the id of a decision under `key`, open under it — over
    /// an earlier one there, which no response takes after.
    pub fn decision(&mut self, stretch: Option<u64>, key: &str) -> u64 {
        self.within(stretch);
        let id = self.fresh();
        self.open.insert(key.to_string(), id);
        id
    }

    /// Rules 2 and 3: the id of a response that carries `key` — the
    /// open decision's under it, taken, or a fresh one.
    pub fn response(&mut self, stretch: Option<u64>, key: Option<&str>) -> u64 {
        self.within(stretch);
        match key.and_then(|key| self.open.remove(key)) {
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
    /// setup, a message is on its way into it,
    /// or it is active — rule 1 of [`Holding`]. Exactly those three.
    pub fn holds_tools(&self) -> bool {
        self.holding.setup.is_busy() || self.pending.is_busy() || self.is_active()
    }

    /// The container was used: the idle clock starts over.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }

    /// Claim the run for a use: touched under its [`Gate`], unless the
    /// idle clock has marked it ending — then
    /// `false`, and the use is to wait for it to be
    /// [`gone`](Self::gone) and start the agent again. The clock's last
    /// look is taken under the same gate, so a run is either claimed
    /// before it looks, which then sees the touch and counts again, or
    /// marked ending before the use claims it.
    pub async fn claim(&self) -> bool {
        let gate = self.gate.lock().await;
        if gate.ending {
            return false;
        }
        self.touch();
        true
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
    pub fn context(&self, civilization: &Arc<Civilization>) -> Context {
        Context {
            civilization: Arc::clone(civilization),
            user: Key::Agent(self.id),
            stamp: Stamp::Agent(self.stamp.clone()),
            served: Arc::clone(&self.served),
            cause: diverge_sdk::civilization::lifecycle::Cause::AgentActive,
        }
    }
}

/// The scope held on a tool: its own container's run on a provider.
pub struct ToolHandle(pub ToolContainerHandle);

impl ToolHandle {
    /// Whether the program, an authorizer, authorizes a request.
    pub async fn authorize(&self, request: authorizer::request::Request) -> Result<authorizer::response::Answer, String> {
        self.0.authorize(request).await.map_err(|error| error.to_string())
    }

    /// The tool's MCP tools, on `session`'s MCP session.
    pub async fn list_tools(&self, session: &attestation::Caller, params: Option<PaginatedRequestParams>) -> Result<ListToolsResult, AskError> {
        self.0.list_tools(session, params).await.map_err(AskError::of)
    }

    /// The tool's MCP resources, on `session`'s MCP session.
    pub async fn list_resources(&self, session: &attestation::Caller, params: Option<PaginatedRequestParams>) -> Result<ListResourcesResult, AskError> {
        self.0.list_resources(session, params).await.map_err(AskError::of)
    }

    /// One call, by the name the tool itself knows, on `session`'s
    /// MCP session.
    pub async fn call_tool(&self, session: &attestation::Caller, params: CallToolRequestParams) -> Result<CallToolResult, AskError> {
        self.0.call_tool(session, params).await.map_err(AskError::of)
    }

    /// One resource read, on `session`'s MCP session.
    pub async fn read_resource(&self, session: &attestation::Caller, params: ReadResourceRequestParams) -> Result<ReadResourceResult, AskError> {
        self.0.read_resource(session, params).await.map_err(AskError::of)
    }

    /// What the tool sends on `session`'s MCP session, for as long as
    /// the scope lives.
    pub async fn notifications(&self, session: &attestation::Caller) -> Result<McpNotificationsStream, String> {
        self.0.notifications(session).await.map_err(|error| error.to_string())
    }

    /// `session`'s MCP session, closed in the tool: the provider's
    /// relay of the proxy's `Closed`, waited for. The rules:
    ///
    /// 1. The session is closed in the container's proxy, which
    ///    answers `Closed` for a session not open as well.
    /// 2. The run's scope ending before the answer is
    ///    [`Interrupted`](AskError::Interrupted): the session ended
    ///    with the container.
    pub async fn close_session(&self, session: &attestation::Caller) -> Result<(), AskError> {
        self.0.close_session(session).await.map_err(AskError::of)
    }

    /// The container's tree, watched.
    pub async fn filetree(&self) -> Result<Frames, String> {
        let stream = self.0.filetree().await.map_err(|error| error.to_string())?;
        // The channel closing with no finish is the run's scope
        // ending — the container stopped — which ends a watch
        // as the run over, not as a failure.
        let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
        Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
    }

    /// One command run in the container, its stream; as
    /// [`Opened::exec`](super::Opened::exec).
    pub async fn exec(&self, command: diverge_sdk::shared::containers::exec::request::Request) -> Result<super::ExecFrames, String> {
        let stream = self.0.exec(command).await.map_err(|error| error.to_string())?;
        let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
        Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
    }

    /// A terminal started in the container; as
    /// [`Opened::terminal_open`](super::Opened::terminal_open).
    pub async fn terminal_open(&self, size: diverge_sdk::shared::containers::terminal::open::Open) -> Result<u32, String> {
        self.0.terminal_open(size).await.map_err(|error| error.to_string())
    }

    /// A held terminal's output; as
    /// [`Opened::terminal_attach`](super::Opened::terminal_attach).
    pub async fn terminal_attach(&self, id: u32) -> Result<super::TerminalFrames, String> {
        let stream = self.0.terminal_attach(id).await.map_err(|error| error.to_string())?;
        let stream = stream.take_while(|frame| std::future::ready(!matches!(frame, Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed))));
        Ok(Box::pin(stream.map(|frame| frame.map_err(|error| error.to_string()))))
    }

    /// Bytes written to a held terminal's stdin.
    pub async fn terminal_stdin(&self, id: u32, bytes: Vec<u8>) -> Result<(), String> {
        self.0.terminal_stdin(id, bytes).await.map_err(|error| error.to_string())
    }

    /// A held terminal's size set.
    pub async fn terminal_resize(&self, id: u32, size: diverge_sdk::shared::containers::terminal::open::Open) -> Result<(), String> {
        self.0.terminal_resize(id, size.cols, size.rows).await.map_err(|error| error.to_string())
    }

    /// A held terminal's shell killed, and the terminal forgotten.
    pub async fn terminal_close(&self, id: u32) -> Result<(), String> {
        self.0.terminal_close(id).await.map_err(|error| error.to_string())
    }

    /// How much memory the container is using, as its provider
    /// answers.
    pub async fn memory_usage(&self) -> Result<diverge_sdk::shared::containers::usage::response::Frame, String> {
        self.0.memory_usage().await.map_err(|error| error.to_string())
    }

    /// How much of its own disk the container is using, as its
    /// provider answers: as [`memory_usage`](Self::memory_usage).
    pub async fn disk_usage(&self) -> Result<diverge_sdk::shared::containers::usage::response::Frame, String> {
        self.0.disk_usage().await.map_err(|error| error.to_string())
    }

    /// One HTTP request through `door` to the program — its frontend
    /// or its API; as [`Opened::door`](super::Opened::door). The run
    /// ending under it ends the answer: with nothing said where nothing
    /// was answered, and as an error after a head, since an answer that
    /// ends well after one is whole.
    pub async fn door<S>(&self, door: super::Door, head: diverge_sdk::shared::containers::frontend::request::Head, body: S) -> Result<(super::DoorFrames, u32), String>
    where
        S: Stream<Item = Result<Bytes, std::convert::Infallible>> + Send + 'static,
    {
        let (stream, write_id) = match door {
            super::Door::Frontend => self.0.frontend(head, body).await,
            super::Door::Api => self.0.api(head, body).await,
        }
        .map_err(|error| error.to_string())?;
        let stream = stream.scan(false, |begun, frame| {
            std::future::ready(match frame {
                Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed) if !*begun => None,
                Err(diverge_sdk::provider::endpoints::containers::client::ChannelStreamError::Closed) => Some(Err("the container stopped before its answer ended".to_string())),
                Err(error) => Some(Err(error.to_string())),
                Ok(frame) => {
                    *begun = true;
                    Some(Ok(frame))
                }
            })
        });
        Ok((Box::pin(stream), write_id))
    }

    /// Take back the body of a request through a door, asked for or
    /// not.
    pub async fn forget(&self, write_id: u32) {
        self.0.forget(write_id).await;
    }

    /// One file read out of the container.
    pub async fn read(&self, path: Vec<String>) -> Result<Pieces, String> {
        let stream = self.0.read(path).await.map_err(|error| error.to_string())?;
        Ok(Box::pin(stream.map(|piece| piece.map_err(|error| error.to_string()))))
    }

    /// One file written into the container, replaced whole.
    pub async fn write<S, E>(&self, path: Vec<String>, content: S) -> Result<(), String>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: std::fmt::Display + Send + 'static,
    {
        self.0.write(path, content).await.map_err(|error| error.to_string())
    }

    /// One file copied into the container under `id` on the same
    /// provider.
    pub async fn transfer(&self, path: Vec<String>, id: String, destination: Vec<String>) -> Result<(), String> {
        self.0.transfer(path, id, destination).await.map_err(|error| error.to_string())
    }

    /// End it: the container stopped.
    pub async fn stop(&self) {
        let _ = self.0.cancel().await;
    }

    /// Wait for its end, however it comes: how it ended, as an
    /// unexpected end would be told — the provider finishing it, the
    /// connection going, or its stream failing, and why.
    pub async fn wait(&self) -> Ended {
        match self.0.ended().await {
            Ok(()) => Ended::Finished,
            Err(WaitError::Closed) => Ended::Closed,
            Err(error) => Ended::Failed(error.to_string()),
        }
    }
}

/// How a run's scope ended, as the civilization heard it: what an end nobody
/// asked for is told as — see [`Ended::reason`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// The scope finished: the provider ended it.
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
    pub fn reason(&self) -> diverge_sdk::civilization::lifecycle::Reason {
        use diverge_sdk::civilization::lifecycle::Reason;
        match self {
            Ended::Finished => Reason::Exited,
            Ended::Closed => Reason::ProviderLost,
            Ended::Failed(_) => Reason::Failed,
        }
    }
}

/// Why an ask into a tool got no answer of the tool's.
#[derive(Debug, Clone, PartialEq)]
pub enum AskError {
    /// The run's scope, or the connection under it, ended before the
    /// tool answered: the ask was interrupted, and the run's
    /// `undeployed` says why.
    Interrupted,
    /// What the tool answered with is over
    /// [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE): said by its
    /// proxy, or found here.
    TooLarge,
    /// The tool's server answered with this MCP error, which is the
    /// caller's as it is.
    Refused(rmcp::model::ErrorData),
    /// Anything else, in the civilization's words.
    Other(String),
}

/// What an [`AskError::TooLarge`] is of.
const ANSWER: &str = "the tool's answer";

impl AskError {
    /// A unary exchange's failure, told apart: the channel closing or
    /// finishing with no answer is the run going down under it.
    fn of<A: diverge_sdk::provider::endpoints::containers::client::Answered<Refusal = rmcp::model::ErrorData>>(error: UnaryError<A>) -> AskError
    where
        UnaryError<A>: std::fmt::Display,
    {
        match error {
            UnaryError::Closed | UnaryError::Unanswered => AskError::Interrupted,
            UnaryError::TooLarge => AskError::TooLarge,
            UnaryError::Refused(error) => AskError::Refused(error),
            error => AskError::Other(error.to_string()),
        }
    }

    /// The MCP error a caller is answered with: an interrupted ask
    /// says so under `data`, with the run's reason when it is known.
    pub fn to_error_data(&self, reason: Option<diverge_sdk::civilization::lifecycle::Reason>) -> rmcp::model::ErrorData {
        match self {
            AskError::Interrupted => {
                let mut data = serde_json::json!({ "interrupted": true });
                if let Some(reason) = reason {
                    data["reason"] = serde_json::to_value(reason).unwrap_or(serde_json::Value::Null);
                }
                rmcp::model::ErrorData::internal_error("the tool's run ended before it answered", Some(data))
            }
            AskError::TooLarge => diverge_sdk::shared::mcp::too_large(ANSWER),
            AskError::Refused(error) => error.clone(),
            AskError::Other(error) => rmcp::model::ErrorData::internal_error(error.clone(), None),
        }
    }
}

impl std::fmt::Display for AskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AskError::Interrupted => f.write_str("the tool's run ended before it answered"),
            AskError::TooLarge => f.write_str(&diverge_sdk::shared::mcp::too_large(ANSWER).message),
            AskError::Refused(error) => f.write_str(&error.message),
            AskError::Other(error) => f.write_str(error),
        }
    }
}

/// A running tool: the scope held on it, what holds it up — see
/// [`idle_tool`](super::idle_tool), which states every hold: a tool's
/// container on a provider.
pub struct ToolRun {
    /// The tool's row.
    pub id: ToolKey,
    /// What the tool is attested as, on everything its server answers,
    /// and recorded as, as a sender and a maker.
    pub stamp: ToolStamp,
    /// The name its MCP server gives itself, folded: its
    /// `serverInfo.name` as its run's id told it, through
    /// [`fold`](diverge_sdk::shared::mcp::prefix::fold). What an agent
    /// it is served to has its tools named under: see
    /// [`prefix`](super::mcp::prefix). Never empty on a run that is
    /// live: a start whose server's name folds to nothing is undone.
    pub name: String,
    /// The provider it runs on, by its identity: what its room is taken
    /// from, what ends its run when the provider's connection is
    /// closed, and what a transfer between two containers is judged by.
    pub provider: Identity,
    /// Which of the civilization's connections to its provider its run
    /// scope is on, by the number its pool gave the connection, as
    /// an agent's run remembers its own.
    pub connection: u64,
    /// The container's id on its provider.
    pub container: String,
    /// The scope.
    pub handle: ToolHandle,
    /// Whether the tool is an eager tool: a tool on record whose template's
    /// mode is, or a tool whose template is. An eager tool is
    /// held, beside everything that holds any tool, by its
    /// attachments, and started again while they hold it.
    pub eager: bool,
    /// What holds it from outside the run: the agents it is served to
    /// that hold their tools now and an eager tool's attachments — the
    /// tool's one
    /// [`Holds`], which outlives the run.
    pub holds: Arc<Holds>,
    /// The scopes its own program has open on its civilization connections,
    /// each holding the run up from its opening to its end: counted
    /// by the run's answerer, which serves those connections — see
    /// [`client`](crate::serve::client).
    pub scopes: Arc<Inflight>,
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
    /// Whether the run has ended: `true` once, when it has, which
    /// [`gone`](Self::gone) waits for.
    pub ended: watch::Sender<bool>,
    /// The tasks that are the run's: the pump and the idle clock.
    pub tasks: Mutex<Vec<AbortHandle>>,
    /// The callers' MCP sessions the tool has been asked on, by
    /// [`key`](diverge_sdk::shared::mcp::session::key), each with the
    /// reader that keeps its notifications on the tool's log from its
    /// first use, as [`tool_log::session`](crate::containers::tool_log::session)
    /// states; a session leaves with its agent, or the run.
    pub sessions: Mutex<HashMap<String, AbortHandle>>,
    /// The run's number, fresh from the civilization: what its log's
    /// lifecycle is kept under — see [`lifecycle`](super::lifecycle).
    pub epoch: u64,
    /// Its log, live, taken when it started: every lifecycle item of
    /// the run is kept through this one.
    pub log: Arc<RunLog<ToolKey>>,
    /// How the run is ending, once whoever ends it first has said: what
    /// its `undeployed` carries. See [`End`].
    pub ending: Mutex<Option<End>>,
}

impl ToolRun {
    /// The container was used.
    pub fn touch(&self) {
        self.touched.send_replace(Instant::now());
    }

    /// Claim the run for a use: touched, under the lock its end is
    /// said under, unless an end has been said already — then `false`,
    /// the run being taken down, and the use is to wait for it to be
    /// [`gone`](Self::gone) and start the tool again. With
    /// [`end_if_idle`](Self::end_if_idle), the one gate between a use
    /// and the idle clock: a run is either claimed before its clock
    /// decides, which then sees the touch and counts again, or ended
    /// before the use claims it, which then starts a new run.
    pub async fn claim(&self) -> bool {
        let ending = self.ending.lock().await;
        if ending.is_some() {
            return false;
        }
        self.touch();
        true
    }

    /// Say the run ends for want of use, under the lock a
    /// [`claim`](Self::claim) is made under, where `idle` — read under
    /// it — says nothing holds or has used it since: whether it was
    /// said. An end said already stands, and is not said again.
    pub async fn end_if_idle(&self, idle: impl FnOnce() -> bool) -> bool {
        let mut ending = self.ending.lock().await;
        if ending.is_some() || !idle() {
            return false;
        }
        *ending = Some(End::Expected);
        true
    }

    /// Wait until the run is gone (see `ended`): at once for one that
    /// is. It is out of the live set by then.
    pub async fn gone(&self) {
        let mut ended = self.ended.subscribe();
        let _ = ended.wait_for(|ended| *ended).await;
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

    /// Attest `meta` as this tool's: the civilization's own word on
    /// everything the tool answers — every result, resource, tool and
    /// notification. Whatever stamp an answer arrives with is
    /// replaced, not trusted.
    pub fn attest(&self, meta: &mut MetaObject) {
        attest(meta, &self.stamp.attestation());
    }
}
