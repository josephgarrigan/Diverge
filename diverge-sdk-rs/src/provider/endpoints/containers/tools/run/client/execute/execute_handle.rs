//! A running tool container, and everything a caller can do with it.

use std::fmt;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::Stream;
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ListResourcesResult, ListToolsResult,
    PaginatedRequestParams, ReadResourceRequestParams, ReadResourceResult,
};

use super::super::channel_request;
use super::{Exec, ExecStream, Filetree, FiletreeStream, Read, ReadStream, Transfer, WritePath};
use crate::wire::encode::{Encode, Writer};
use crate::provider::endpoints::containers::client::answered::{
    Authorizer, McpCallTool, McpCloseSession, McpListResources, McpListTools, McpNotifications, McpReadResource,
};
use crate::provider::endpoints::containers::client::{ChannelStream, OpenError, Scoped, UnaryError, WaitError};
use crate::provider::endpoints::containers::tools::run::server;
use crate::shared::containers::exec;
use crate::shared::containers::terminal;
use crate::shared::containers::usage;
use crate::provider::endpoints::containers::client::answered::Usage;
use crate::provider::endpoints::containers::client::answered::{ApiOutput, FrontendOutput, TerminalDone, TerminalOpened, TerminalOutput};
use crate::shared::containers::{api, authorizer};
use crate::shared::containers::frontend;
use crate::shared::containers::{read, transfer, write_path};
use crate::shared::mcp;
use crate::shared::mcp::attestation::Caller;
use crate::shared::mcp::session::Sessioned;

/// The servers' notifications, for as long as the channel lives.
pub type McpNotificationsStream = ChannelStream<McpNotifications>;

/// The scope a run opened, held for the container's life.
///
/// Every channel a caller may open into a tool container is a method
/// here: the tree watched, a file read or written, the image's
/// DIVERGE.md, the five MCP exchanges into the server the container
/// runs, and the cancel. What the proxy says of the
/// container's activity is not: it is the
/// [`ExecuteStream`](super::ExecuteStream) `execute` handed back
/// beside this. Each opens its own channel, so several may be in
/// flight at once. Clones share the scope, and [`ended`](Self::ended)
/// on any of them reports the same end.
///
/// # Dropping it does nothing; dropping the run's stream cancels
///
/// A handle is a way in, and any number of clones of it may be held:
/// dropping one sends nothing. What holds the run is its
/// [`ExecuteStream`](super::ExecuteStream): dropped before the run's
/// finish, it sends the run's cancel by itself, which stops the
/// container (see [`cancel`](crate::wire::cancel)). So ending a run is
/// [`cancel`](Self::cancel), letting go of its stream, or the
/// connection going. A channel's stream — a file tree, a read, a
/// command, a terminal's output, a frontend or API request, a stream
/// of notifications — dropped before its finish sends that channel's
/// own cancel, and the run goes on.
#[derive(Debug, Clone)]
pub struct ExecuteHandle(Arc<Scoped>);

/// One channel request of this family, as its bytes.
fn payload(frame: &channel_request::Frame) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = Vec::new();
    frame.encode(&mut Writer::new(&mut bytes))?;
    Ok(bytes)
}

impl ExecuteHandle {
    pub(super) fn new(scoped: Arc<Scoped>) -> Self {
        ExecuteHandle(scoped)
    }

    /// The scope's number, as this end minted it.
    pub fn scope(&self) -> u32 {
        self.0.scope()
    }

    /// The run's end: `Ok` when the scope finishes as it should — a
    /// cancel, or the container's own end — and the provider's error
    /// when it ended that way. Resolves once and answers the same way
    /// again after.
    ///
    /// # It reads nothing
    ///
    /// The main stream is the container's activity, and the
    /// [`ExecuteStream`](super::ExecuteStream) `execute` handed back
    /// is its reader. This waits for that reader to reach the end, so
    /// that no word is lost to a caller who only wanted to know the
    /// run is over; a caller that wants the end and not the activity
    /// drains the stream.
    pub async fn ended(&self) -> Result<(), WaitError<server::response::FrameError>> {
        self.0.ended().await
    }

    /// Cancel the run: stop the container. The channel this opens is
    /// answered with a bare finish; what follows is the scope's own
    /// finish, on [`ended`](Self::ended).
    pub async fn cancel(&self) -> Result<(), OpenError> {
        let payload = payload(&channel_request::Frame::Cancel).map_err(OpenError::Request)?;
        self.0.bare(&payload).await.map_err(OpenError::Send)
    }

    /// Watch the container's tree: a snapshot, then every change.
    pub async fn filetree(&self) -> Result<FiletreeStream, OpenError> {
        let payload = payload(&channel_request::Frame::Filetree).map_err(OpenError::Request)?;
        self.0.open::<Filetree>(&payload).await.map_err(OpenError::Send)
    }

    /// Read one file out of the container, as path components from
    /// its root.
    pub async fn read(&self, path: Vec<String>) -> Result<ReadStream, OpenError> {
        let payload = payload(&channel_request::Frame::Read(read::request::Request { path }))
            .map_err(OpenError::Request)?;
        self.0.open::<Read>(&payload).await.map_err(OpenError::Send)
    }

    /// Run one command in the container, its output streamed (see
    /// [`exec`](crate::shared::containers::exec)). Dropping the stream
    /// before its finish sends the channel's cancel, which kills the
    /// command.
    pub async fn exec(&self, command: exec::request::Request) -> Result<ExecStream, OpenError> {
        let payload = payload(&channel_request::Frame::Exec(command)).map_err(OpenError::Request)?;
        self.0.open::<Exec>(&payload).await.map_err(OpenError::Send)
    }

    /// Start a terminal the provider holds, and answer its id (see
    /// [`session`](crate::shared::containers::terminal::session)).
    pub async fn terminal_open(&self, size: terminal::open::Open) -> Result<u32, UnaryError<TerminalOpened>> {
        let payload = payload(&channel_request::Frame::TerminalOpen(size)).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalOpened>(&payload).await
    }

    /// Stream a held terminal's output: its scrollback, then live.
    /// Dropping the stream before its finish sends the detach; the
    /// terminal goes on.
    pub async fn terminal_attach(&self, id: u32) -> Result<ChannelStream<TerminalOutput>, OpenError> {
        let payload = payload(&channel_request::Frame::TerminalAttach(terminal::session::Id { id })).map_err(OpenError::Request)?;
        self.0.open::<TerminalOutput>(&payload).await.map_err(OpenError::Send)
    }

    /// Write bytes to a held terminal's stdin; resolves once written.
    pub async fn terminal_stdin(&self, id: u32, bytes: Vec<u8>) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalStdin { id, bytes }).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// Set a held terminal's size.
    pub async fn terminal_resize(&self, id: u32, cols: u16, rows: u16) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalResize(terminal::session::Resize { id, cols, rows })).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// Kill a held terminal's shell.
    pub async fn terminal_close(&self, id: u32) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalClose(terminal::session::Id { id })).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// How much memory the container is using, as the provider
    /// measures it now: the count, `Unsupported`, or its error.
    pub async fn memory_usage(&self) -> Result<usage::response::Frame, UnaryError<Usage>> {
        let payload = payload(&channel_request::Frame::MemoryUsage).map_err(UnaryError::Request)?;
        self.0.unary::<Usage>(&payload).await
    }

    /// How much of its own disk the container is using, as the
    /// provider measures it now: the count, `Unsupported`, or its
    /// error.
    pub async fn disk_usage(&self) -> Result<usage::response::Frame, UnaryError<Usage>> {
        let payload = payload(&channel_request::Frame::DiskUsage).map_err(UnaryError::Request)?;
        self.0.unary::<Usage>(&payload).await
    }

    /// One HTTP request to the program's frontend: `head`, its body
    /// `body`'s pieces, which the provider asks for; its answer as a
    /// stream, and the write id the body is kept under until
    /// [`forget`](Self::forget) takes it back. Dropping the stream
    /// before its finish sends the channel's cancel, which drops the
    /// request.
    pub async fn frontend<S, E>(&self, head: frontend::request::Head, body: S) -> Result<(ChannelStream<FrontendOutput>, u32), OpenError>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        self.0
            .open_writing::<FrontendOutput, S, E>(move |write_id| payload(&channel_request::Frame::Frontend(frontend::request::Request { write_id, head })), body)
            .await
    }

    /// One HTTP request to the program's API: `head`, its body `body`'s
    /// pieces, which the provider asks for; its answer as a stream, and
    /// the write id the body is kept under until
    /// [`forget`](Self::forget) takes it back. Dropping the stream
    /// before its finish sends the channel's cancel, which drops the
    /// request. A [`frontend`](Self::frontend) request's twin, under
    /// the channel's other tag.
    pub async fn api<S, E>(&self, head: api::request::Head, body: S) -> Result<(ChannelStream<ApiOutput>, u32), OpenError>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        self.0
            .open_writing::<ApiOutput, S, E>(move |write_id| payload(&channel_request::Frame::Api(api::request::Request { write_id, head })), body)
            .await
    }

    /// Take back a body kept for a request whose provider never asked
    /// for it: called once the request's stream is done.
    pub async fn forget(&self, write_id: u32) {
        self.0.forget(write_id).await;
    }

    /// Write one file into the container, whole, from `content`'s
    /// pieces; resolves when it is at the path.
    pub async fn write<S, E>(&self, path: Vec<String>, content: S) -> Result<(), UnaryError<WritePath>>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        self.0
            .write::<WritePath, S, E>(
                move |write_id| {
                    payload(&channel_request::Frame::Write(write_path::request::Request {
                        write_id,
                        path,
                    }))
                },
                content,
            )
            .await
    }

    /// Copy one file out of this container into the container under
    /// `id`, at `destination`, without the bytes passing through here;
    /// resolves when it is at the destination. The caller must be
    /// running both containers, or the provider refuses.
    pub async fn transfer(&self, path: Vec<String>, id: String, destination: Vec<String>) -> Result<(), UnaryError<Transfer>> {
        let payload = payload(&channel_request::Frame::Transfer(transfer::request::Request { path, id, destination }))
            .map_err(UnaryError::Request)?;
        self.0.unary::<Transfer>(&payload).await
    }


    /// `tools/list` against the server inside the container, on
    /// `session`'s MCP session.
    pub async fn list_tools(
        &self,
        session: &Caller,
        params: Option<PaginatedRequestParams>,
    ) -> Result<ListToolsResult, UnaryError<McpListTools>> {
        let request = Sessioned { session: session.clone(), request: mcp::list_tools::request::Request(params) };
        let payload = payload(&channel_request::Frame::McpListTools(request))
            .map_err(UnaryError::Request)?;
        self.0.unary::<McpListTools>(&payload).await
    }

    /// `resources/list` against the server inside the container, on
    /// `session`'s MCP session.
    pub async fn list_resources(
        &self,
        session: &Caller,
        params: Option<PaginatedRequestParams>,
    ) -> Result<ListResourcesResult, UnaryError<McpListResources>> {
        let request = Sessioned { session: session.clone(), request: mcp::list_resources::request::Request(params) };
        let payload = payload(&channel_request::Frame::McpListResources(request))
        .map_err(UnaryError::Request)?;
        self.0.unary::<McpListResources>(&payload).await
    }

    /// `tools/call` against the server inside the container, on
    /// `session`'s MCP session.
    pub async fn call_tool(
        &self,
        session: &Caller,
        params: CallToolRequestParams,
    ) -> Result<CallToolResult, UnaryError<McpCallTool>> {
        let request = Sessioned { session: session.clone(), request: mcp::call_tool::request::Request(params) };
        let payload = payload(&channel_request::Frame::McpCallTool(request))
            .map_err(UnaryError::Request)?;
        self.0.unary::<McpCallTool>(&payload).await
    }

    /// `resources/read` against the server inside the container, on
    /// `session`'s MCP session.
    pub async fn read_resource(
        &self,
        session: &Caller,
        params: ReadResourceRequestParams,
    ) -> Result<ReadResourceResult, UnaryError<McpReadResource>> {
        let request = Sessioned { session: session.clone(), request: mcp::read_resource::request::Request(params) };
        let payload = payload(&channel_request::Frame::McpReadResource(request))
        .map_err(UnaryError::Request)?;
        self.0.unary::<McpReadResource>(&payload).await
    }

    /// Everything the server inside the container says on its own
    /// account on `session`'s MCP session, for as long as the channel
    /// lives.
    pub async fn notifications(&self, session: &Caller) -> Result<McpNotificationsStream, OpenError> {
        let request = Sessioned { session: session.clone(), request: mcp::notifications::request::Request };
        let payload = payload(&channel_request::Frame::McpNotifications(request))
        .map_err(OpenError::Request)?;
        self.0.open::<McpNotifications>(&payload).await.map_err(OpenError::Send)
    }

    /// Close `session`'s MCP session in the container, relayed through
    /// the provider to the proxy: resolves once the proxy has removed
    /// it, or found none open, which is closed all the same. The
    /// caller's side asks it when the session is over on its side; the
    /// proxy's error is [`Refused`](UnaryError::Refused).
    pub async fn close_session(&self, session: &Caller) -> Result<(), UnaryError<McpCloseSession>> {
        let request = Sessioned { session: session.clone(), request: mcp::close_session::request::Request };
        let payload = payload(&channel_request::Frame::McpCloseSession(request))
            .map_err(UnaryError::Request)?;
        self.0.unary::<McpCloseSession>(&payload).await
    }

    /// Ask the program whether a request is authorized. Resolves once it
    /// has answered, however long that takes; why it gave no answer is
    /// [`Refused`](UnaryError::Refused).
    pub async fn authorize(&self, request: authorizer::request::Request) -> Result<authorizer::response::Answer, UnaryError<Authorizer>> {
        let payload = payload(&channel_request::Frame::Authorizer(request)).map_err(UnaryError::Request)?;
        self.0.unary::<Authorizer>(&payload).await
    }
}
