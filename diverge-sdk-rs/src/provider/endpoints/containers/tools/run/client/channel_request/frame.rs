//! What a client's channel request frame carries for a tool container
//! run.

use std::error::Error;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::mcp;
use crate::shared::mcp::session::Sessioned;
use crate::shared::containers::exec;
use crate::shared::containers::{api, authorizer};
use crate::shared::containers::frontend;
use crate::shared::containers::terminal;
use crate::shared::containers::{postgres, read, transfer, write_path};
use crate::shared::containers::civilization;

/// What a caller asks a provider for while a tool container runs.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own bytes.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`Cancel`](Self::Cancel) |
/// | `1` | [`Filetree`](Self::Filetree) |
/// | `2` | [`Read`](Self::Read) |
/// | `3` | [`Write`](Self::Write) |
/// | `4` | [`Transfer`](Self::Transfer) |
/// | `5` | [`Postgres`](Self::Postgres) |
/// | `6` | unused |
/// | `7` | [`Civilization`](Self::Civilization) |
/// | `8` | [`McpListTools`](Self::McpListTools) |
/// | `9` | [`McpListResources`](Self::McpListResources) |
/// | `10` | [`McpCallTool`](Self::McpCallTool) |
/// | `11` | [`McpReadResource`](Self::McpReadResource) |
/// | `12` | [`McpNotifications`](Self::McpNotifications) |
/// | `13` | unused |
/// | `14` | unused |
/// | `15` | [`Exec`](Self::Exec) |
/// | `16` | [`TerminalOpen`](Self::TerminalOpen) |
/// | `17` | [`TerminalAttach`](Self::TerminalAttach) |
/// | `18` | [`TerminalStdin`](Self::TerminalStdin) |
/// | `19` | [`TerminalResize`](Self::TerminalResize) |
/// | `20` | [`TerminalClose`](Self::TerminalClose) |
/// | `21` | [`Frontend`](Self::Frontend) |
/// | `22` | [`McpCloseSession`](Self::McpCloseSession) |
/// | `23` | [`Api`](Self::Api) |
/// | `24` | [`FiletreeCancel`](Self::FiletreeCancel) |
/// | `25` | [`ReadCancel`](Self::ReadCancel) |
/// | `26` | [`ExecCancel`](Self::ExecCancel) |
/// | `27` | [`TerminalDetach`](Self::TerminalDetach) |
/// | `28` | [`FrontendCancel`](Self::FrontendCancel) |
/// | `29` | [`ApiCancel`](Self::ApiCancel) |
/// | `30` | [`McpNotificationsCancel`](Self::McpNotificationsCancel) |
/// | `31` | [`WriteCancel`](Self::WriteCancel) |
/// | `32` | [`TransferCancel`](Self::TransferCancel) |
/// | `33` | [`MemoryUsage`](Self::MemoryUsage) |
/// | `34` | [`DiskUsage`](Self::DiskUsage) |
/// | `35` | [`Authorizer`](Self::Authorizer) |
///
/// The first seven tags are the same in every container scope — the
/// seventh unused in each, where an image's document was once asked
/// for and is now read on the image's own scope — in the same
/// order, so a reader of one is a reader of all; what follows is this
/// family's own exchange. Tag `13` is unused: it once carried a mount
/// made while the container ran, and it is never given to another
/// request. Tag `14` is unused: it
/// once carried a feed of values to the program, and it is never
/// given to another request. All of them but the
/// first reach INTO the container, which is the thing a caller cannot
/// dial: it runs on the provider. That is the whole reason these
/// channels open outward from the client rather than the other way.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// Cancel the run: stop the container. Tag `0`.
    ///
    /// # Its answer is a bare finish
    ///
    /// It is the scope's cancel, as [`cancel`](crate::wire::cancel)
    /// states one: it needs no room, and is acted on where it arrives.
    /// This channel is answered with a bare finish, and then comes the
    /// end of the SCOPE — a
    /// [`ResponseFinish`](crate::wire::frame::server::ServerFrame::ResponseFinish),
    /// after which nothing bearing this scope follows on any channel.
    ///
    /// # What it adds over closing the connection
    ///
    /// The scope IS the container's life, so dropping the connection
    /// stops it too. The difference is that a provider cannot tell a
    /// deliberate exit from a network that stopped answering, and has
    /// to wait to find out. This is unambiguous and immediate: a
    /// caller that says so is not gone, it is finished.
    ///
    Cancel,
    /// The container's filesystem, watched. Tag `1`.
    ///
    /// Carries nothing — the variant is bare — and the provider answers
    /// with a snapshot and then every change, for as long as the
    /// channel lives. See
    /// [`filetree`](crate::shared::containers::filetree).
    Filetree,
    /// One file, read out of the container. Tag `2`.
    ///
    /// See [`read`](crate::shared::containers::read) for why this is
    /// one file and never a directory.
    Read(read::request::Request),
    /// One file, written into the container. Tag `3`.
    ///
    /// Carries no content. The provider answers by opening a channel
    /// of its own asking for it — see
    /// [`write_path`](crate::shared::containers::write_path) for why
    /// it travels that direction, and
    /// [`write_bytes`](crate::shared::containers::write_bytes) for
    /// what comes back.
    Write(write_path::request::Request),
    /// One file, copied into another container. Tag `4`.
    ///
    /// The other container by its id, and the caller must be running
    /// it. The provider reads the file out of this
    /// container and writes it into that one on its own connections
    /// to the two proxies, and nothing of the file comes back here —
    /// one answer does. See
    /// [`transfer`](crate::shared::containers::transfer) for the rule.
    Transfer(transfer::request::Request),
    /// The caller's half of a database connection. Tag `5`.
    ///
    /// Opened once the caller has taken the provider's half, quoting
    /// the same connection; what comes back is everything the
    /// container wrote. See
    /// [`postgres`](crate::shared::containers::postgres) for the pair.
    Postgres(postgres::request::Postgres),
    /// A civilization connection the container's program opened, by the id
    /// the provider announced: this end's half of it. Tag `7`.
    ///
    /// What comes back on it is everything the PROGRAM sends, as
    /// [`civilization::client::Frame`](crate::shared::containers::civilization::client::Frame)s;
    /// its finish is the program's socket ended. See
    /// [`civilization`](crate::shared::containers::civilization) for the pair.
    Civilization(civilization::request::Civilization),
    /// What tools are there. Tag `8`.
    ///
    /// One of the five exchanges [`shared::mcp`](crate::shared::mcp)
    /// defines, each [`Sessioned`]: the caller whose MCP session it
    /// belongs to, carried through to the container's proxy, as
    /// [`session`](crate::shared::mcp::session) states. See [`mcp::list_tools`](crate::shared::mcp::list_tools)
    /// for what it asks and what answers it.
    McpListTools(Sessioned<mcp::list_tools::request::Request>),
    /// What resources are there. Tag `9`.
    ///
    /// One of the five exchanges [`shared::mcp`](crate::shared::mcp)
    /// defines. See
    /// [`mcp::list_resources`](crate::shared::mcp::list_resources) for
    /// what it asks and what answers it.
    McpListResources(Sessioned<mcp::list_resources::request::Request>),
    /// Run one tool. Tag `10`.
    ///
    /// One of the five exchanges [`shared::mcp`](crate::shared::mcp)
    /// defines. See [`mcp::call_tool`](crate::shared::mcp::call_tool)
    /// for what it asks and what answers it.
    McpCallTool(Sessioned<mcp::call_tool::request::Request>),
    /// Read one resource. Tag `11`.
    ///
    /// One of the five exchanges [`shared::mcp`](crate::shared::mcp)
    /// defines. See
    /// [`mcp::read_resource`](crate::shared::mcp::read_resource) for
    /// what it asks and what answers it.
    McpReadResource(Sessioned<mcp::read_resource::request::Request>),
    /// Everything the server says on its own account. Tag `12`.
    ///
    /// One of the five exchanges [`shared::mcp`](crate::shared::mcp)
    /// defines. See
    /// [`mcp::notifications`](crate::shared::mcp::notifications) for
    /// what it asks and what answers it.
    McpNotifications(Sessioned<mcp::notifications::request::Request>),
    /// Run one command in the container, its output streamed: the
    /// provider opens an exec scope on the proxy and relays the stream,
    /// as [`exec`](crate::shared::containers::exec) states it. The
    /// channel's cancel, [`ExecCancel`](Self::ExecCancel), kills the
    /// command.
    Exec(exec::request::Request),
    /// Start a terminal the provider holds, answered by its id (see
    /// [`session`](crate::shared::containers::terminal::session)).
    TerminalOpen(terminal::open::Open),
    /// Stream a held terminal's output: its scrollback, then live.
    TerminalAttach(terminal::session::Id),
    /// Write bytes to a held terminal's stdin.
    TerminalStdin {
        /// The terminal.
        id: u32,
        /// What is written.
        bytes: Vec<u8>,
    },
    /// Set a held terminal's size.
    TerminalResize(terminal::session::Resize),
    /// Kill a held terminal's shell.
    TerminalClose(terminal::session::Id),
    /// One HTTP request to the program's frontend, its body asked for
    /// by its write id as a write's content is (see
    /// [`frontend`](crate::shared::containers::frontend)).
    Frontend(frontend::request::Request),
    /// The caller's MCP session, closed. Tag `22`.
    ///
    /// Not one of the five: the caller's side says it is done with the
    /// session it names. The rules:
    ///
    /// 1. The session closed is the one the [`Sessioned`] caller names,
    ///    by its [`key`](crate::shared::mcp::session::key); the request
    ///    carries nothing else.
    /// 2. The provider relays it to the container's proxy as it came,
    ///    and the proxy's answer back, as it does the five.
    /// 3. It is answered once — by a
    ///    [`close_session::response::Frame`](crate::shared::mcp::close_session::response::Frame),
    ///    `Closed` or the error — and then the finish; a session that is
    ///    not open is `Closed` all the same.
    /// 4. It is not the container's activity: it activates nothing.
    ///
    /// See [`mcp::close_session`](crate::shared::mcp::close_session).
    McpCloseSession(Sessioned<mcp::close_session::request::Request>),
    /// One HTTP request to the program's API, its body asked for by
    /// its write id as a write's content is (see
    /// [`api`](crate::shared::containers::api)). Tag `23`.
    ///
    /// A frontend request's twin beneath another prefix: the same
    /// request, the same answer, the same rules.
    Api(api::request::Request),
    /// Stop a file tree. Tag `24`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Filetree`](Self::Filetree): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    FiletreeCancel(u32),
    /// Stop a read. Tag `25`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Read`](Self::Read): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    ReadCancel(u32),
    /// Stop a command: it is killed, as its process group. Tag `26`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Exec`](Self::Exec): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    ExecCancel(u32),
    /// Stop following a terminal's output: the session, and its shell, live on, to be attached to again or closed by [`TerminalClose`](Self::TerminalClose). Tag `27`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`TerminalOpen`](Self::TerminalOpen) or [`TerminalAttach`](Self::TerminalAttach): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    TerminalDetach(u32),
    /// Stop a frontend request: it is dropped. Tag `28`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Frontend`](Self::Frontend): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    FrontendCancel(u32),
    /// Stop an API request: it is dropped. Tag `29`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Api`](Self::Api): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    ApiCancel(u32),
    /// Stop a stream of notifications. Tag `30`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`McpNotifications`](Self::McpNotifications): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    McpNotificationsCancel(u32),
    /// Stop a write: the content is asked for no further, and the file is as it was. Tag `31`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Write`](Self::Write): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    WriteCancel(u32),
    /// Stop a transfer: the file is read and written no further, and the destination is as it was. Tag `32`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Transfer`](Self::Transfer): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    TransferCancel(u32),
    /// Ask how much memory the container is using. No body: there is
    /// nothing to say.
    ///
    /// Answered with exactly one
    /// [`usage::response::Frame`](crate::shared::containers::usage::response::Frame)
    /// — the count in bytes, `Unsupported` where the provider does not
    /// hold `memory_usage` out, or its error — and the channel's
    /// finish. It has no cancel: it is one answer, and soon. See
    /// [`usage`](crate::shared::containers::usage) for what is
    /// counted.
    MemoryUsage,
    /// Ask how much of its own disk the container is using: what it
    /// has written to its own writable layer. No body.
    ///
    /// Answered as [`MemoryUsage`](Self::MemoryUsage) is, `Unsupported`
    /// where the provider does not hold `disk_usage` out.
    DiskUsage,
    /// Ask the program whether a request is authorized. Tag `35`.
    ///
    /// Answered once, by an
    /// [`authorizer::response::Frame`](crate::shared::containers::authorizer::response::Frame),
    /// and then the finish. The provider relays the question to the
    /// container's proxy as it came, and the proxy's answer back. It is
    /// not the container's activity. See
    /// [`authorizer`](crate::shared::containers::authorizer).
    Authorizer(authorizer::request::Request),
}

/// Tag for [`Frame::Cancel`].
const CANCEL: u8 = 0;

/// Tag for [`Frame::Filetree`].
const FILETREE: u8 = 1;

/// Tag for [`Frame::Read`].
const READ: u8 = 2;

/// Tag for [`Frame::Write`].
const WRITE: u8 = 3;

/// Tag for [`Frame::Transfer`].
const TRANSFER: u8 = 4;

/// Tag for [`Frame::Postgres`].
const POSTGRES: u8 = 5;

/// Tag for [`Frame::Civilization`].
const CIVILIZATION: u8 = 7;

/// Tag for [`Frame::McpListTools`].
const MCP_LIST_TOOLS: u8 = 8;

/// Tag for [`Frame::McpListResources`].
const MCP_LIST_RESOURCES: u8 = 9;

/// Tag for [`Frame::McpCallTool`].
const MCP_CALL_TOOL: u8 = 10;

/// Tag for [`Frame::McpReadResource`].
const MCP_READ_RESOURCE: u8 = 11;

/// Tag for [`Frame::McpNotifications`].
const MCP_NOTIFICATIONS: u8 = 12;

/// Tag for [`Frame::Exec`].
const EXEC: u8 = 15;

/// Tag for [`Frame::TerminalOpen`].
const TERMINAL_OPEN: u8 = 16;

/// Tag for [`Frame::TerminalAttach`].
const TERMINAL_ATTACH: u8 = 17;

/// Tag for [`Frame::TerminalStdin`].
const TERMINAL_STDIN: u8 = 18;

/// Tag for [`Frame::TerminalResize`].
const TERMINAL_RESIZE: u8 = 19;

/// Tag for [`Frame::TerminalClose`].
const TERMINAL_CLOSE: u8 = 20;

/// Tag for [`Frame::Frontend`].
const FRONTEND: u8 = 21;

/// Tag for [`Frame::McpCloseSession`].
const MCP_CLOSE_SESSION: u8 = 22;

/// Tag for [`Frame::Api`].
const API: u8 = 23;

/// Tag for [`Frame::FiletreeCancel`].
const FILETREE_CANCEL: u8 = 24;

/// Tag for [`Frame::ReadCancel`].
const READ_CANCEL: u8 = 25;

/// Tag for [`Frame::ExecCancel`].
const EXEC_CANCEL: u8 = 26;

/// Tag for [`Frame::TerminalDetach`].
const TERMINAL_DETACH: u8 = 27;

/// Tag for [`Frame::FrontendCancel`].
const FRONTEND_CANCEL: u8 = 28;

/// Tag for [`Frame::ApiCancel`].
const API_CANCEL: u8 = 29;

/// Tag for [`Frame::McpNotificationsCancel`].
const MCP_NOTIFICATIONS_CANCEL: u8 = 30;

/// Tag for [`Frame::WriteCancel`].
const WRITE_CANCEL: u8 = 31;

/// Tag for [`Frame::TransferCancel`].
const TRANSFER_CANCEL: u8 = 32;

/// Tag for [`Frame::MemoryUsage`].
const MEMORY_USAGE: u8 = 33;

/// Tag for [`Frame::DiskUsage`].
const DISK_USAGE: u8 = 34;

/// Tag for [`Frame::Authorizer`].
const AUTHORIZER: u8 = 35;

/// What the request says of cancels: [`Frame::Cancel`] ends its scope,
/// and each of these channels is stopped by a cancel of its own —
/// a write, a transfer, a file tree, a read, a command, a terminal's output, a frontend request, an API request, and a stream of notifications.
pub const CANCELS: crate::wire::cancel::Cancels = crate::wire::cancel::Cancels::scope(CANCEL).with_channels(&[(WRITE, WRITE_CANCEL), (TRANSFER, TRANSFER_CANCEL), (FILETREE, FILETREE_CANCEL), (READ, READ_CANCEL), (EXEC, EXEC_CANCEL), (TERMINAL_OPEN, TERMINAL_DETACH), (TERMINAL_ATTACH, TERMINAL_DETACH), (FRONTEND, FRONTEND_CANCEL), (API, API_CANCEL), (MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL)]);

impl Encode for Frame {
    /// The ordinary JSON failure, from whichever half has one.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Cancel => {
                out.extend_from_slice(&[CANCEL]);
                Ok(())
            }
            Frame::Filetree => {
                out.extend_from_slice(&[FILETREE]);
                Ok(())
            }
            Frame::Read(request) => {
                out.extend_from_slice(&[READ]);
                request.encode(out)
            }
            Frame::Write(request) => {
                out.extend_from_slice(&[WRITE]);
                request.encode(out)
            }
            Frame::Transfer(request) => {
                out.extend_from_slice(&[TRANSFER]);
                request.encode(out)
            }
            Frame::Postgres(request) => {
                out.extend_from_slice(&[POSTGRES]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::Civilization(request) => {
                out.extend_from_slice(&[CIVILIZATION]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::McpListTools(request) => {
                out.extend_from_slice(&[MCP_LIST_TOOLS]);
                request.encode(out)
            }
            Frame::McpListResources(request) => {
                out.extend_from_slice(&[MCP_LIST_RESOURCES]);
                request.encode(out)
            }
            Frame::McpCallTool(request) => {
                out.extend_from_slice(&[MCP_CALL_TOOL]);
                request.encode(out)
            }
            Frame::McpReadResource(request) => {
                out.extend_from_slice(&[MCP_READ_RESOURCE]);
                request.encode(out)
            }
            Frame::McpNotifications(request) => {
                out.extend_from_slice(&[MCP_NOTIFICATIONS]);
                request.encode(out)
            }
            Frame::Exec(request) => {
                out.extend_from_slice(&[EXEC]);
                request.encode(out)
            }
            Frame::TerminalOpen(size) => {
                out.extend_from_slice(&[TERMINAL_OPEN]);
                size.encode(out)
            }
            Frame::TerminalAttach(id) => {
                out.extend_from_slice(&[TERMINAL_ATTACH]);
                serde_json::to_writer(out, id)
            }
            Frame::TerminalStdin { id, bytes } => {
                out.extend_from_slice(&[TERMINAL_STDIN]);
                terminal::session::Stdin { id: *id, bytes }.encode(out).unwrap_or_else(|never| match never {});
                Ok(())
            }
            Frame::TerminalResize(resize) => {
                out.extend_from_slice(&[TERMINAL_RESIZE]);
                serde_json::to_writer(out, resize)
            }
            Frame::TerminalClose(id) => {
                out.extend_from_slice(&[TERMINAL_CLOSE]);
                serde_json::to_writer(out, id)
            }
            Frame::Frontend(request) => {
                out.extend_from_slice(&[FRONTEND]);
                serde_json::to_writer(out, request)
            }
            Frame::McpCloseSession(request) => {
                out.extend_from_slice(&[MCP_CLOSE_SESSION]);
                request.encode(out)
            }
            Frame::Api(request) => {
                out.extend_from_slice(&[API]);
                serde_json::to_writer(out, request)
            }
            Frame::FiletreeCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(FILETREE_CANCEL, *channel));
                Ok(())
            }
            Frame::ReadCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(READ_CANCEL, *channel));
                Ok(())
            }
            Frame::ExecCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(EXEC_CANCEL, *channel));
                Ok(())
            }
            Frame::TerminalDetach(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(TERMINAL_DETACH, *channel));
                Ok(())
            }
            Frame::FrontendCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(FRONTEND_CANCEL, *channel));
                Ok(())
            }
            Frame::ApiCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(API_CANCEL, *channel));
                Ok(())
            }
            Frame::McpNotificationsCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(MCP_NOTIFICATIONS_CANCEL, *channel));
                Ok(())
            }
            Frame::WriteCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(WRITE_CANCEL, *channel));
                Ok(())
            }
            Frame::TransferCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(TRANSFER_CANCEL, *channel));
                Ok(())
            }
            Frame::MemoryUsage => {
                out.extend_from_slice(&[MEMORY_USAGE]);
                Ok(())
            }
            Frame::DiskUsage => {
                out.extend_from_slice(&[DISK_USAGE]);
                Ok(())
            }
            Frame::Authorizer(request) => {
                out.extend_from_slice(&[AUTHORIZER]);
                request.encode(out)
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Several ways to fail, and the parses among them name which.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CANCEL => Ok(Frame::Cancel),
            FILETREE => Ok(Frame::Filetree),
            READ => read::request::Request::decode(rest)
                .map(Frame::Read)
                .map_err(FrameError::Read),
            WRITE => write_path::request::Request::decode(rest)
                .map(Frame::Write)
                .map_err(FrameError::Write),
            TRANSFER => transfer::request::Request::decode(rest)
                .map(Frame::Transfer)
                .map_err(FrameError::Transfer),
            POSTGRES => postgres::request::Postgres::decode(rest)
                .map(Frame::Postgres)
                .map_err(FrameError::Postgres),
            CIVILIZATION => civilization::request::Civilization::decode(rest)
                .map(Frame::Civilization)
                .map_err(FrameError::Civilization),
            MCP_LIST_TOOLS => Sessioned::<mcp::list_tools::request::Request>::decode(rest)
                .map(Frame::McpListTools)
                .map_err(FrameError::McpParams),
            MCP_LIST_RESOURCES => {
                Sessioned::<mcp::list_resources::request::Request>::decode(rest)
                    .map(Frame::McpListResources)
                    .map_err(FrameError::McpParams)
            }
            MCP_CALL_TOOL => Sessioned::<mcp::call_tool::request::Request>::decode(rest)
                .map(Frame::McpCallTool)
                .map_err(FrameError::McpParams),
            MCP_READ_RESOURCE => {
                Sessioned::<mcp::read_resource::request::Request>::decode(rest)
                    .map(Frame::McpReadResource)
                    .map_err(FrameError::McpParams)
            }
            MCP_NOTIFICATIONS => Sessioned::<mcp::notifications::request::Request>::decode(rest)
                .map(Frame::McpNotifications)
                .map_err(FrameError::McpParams),
            EXEC => exec::request::Request::decode(rest)
                .map(Frame::Exec)
                .map_err(FrameError::Exec),
            TERMINAL_OPEN => terminal::open::Open::decode(rest)
                .map(Frame::TerminalOpen)
                .map_err(FrameError::Terminal),
            TERMINAL_ATTACH => crate::wire::decode::json(rest)
                .map(Frame::TerminalAttach)
                .map_err(FrameError::Terminal),
            TERMINAL_STDIN => terminal::session::Stdin::decode(rest)
                .map(|stdin| Frame::TerminalStdin { id: stdin.id, bytes: stdin.bytes.to_vec() })
                .map_err(|_| FrameError::TerminalStdin),
            TERMINAL_RESIZE => crate::wire::decode::json(rest)
                .map(Frame::TerminalResize)
                .map_err(FrameError::Terminal),
            TERMINAL_CLOSE => crate::wire::decode::json(rest)
                .map(Frame::TerminalClose)
                .map_err(FrameError::Terminal),
            FRONTEND => crate::wire::decode::json(rest)
                .map(Frame::Frontend)
                .map_err(FrameError::Frontend),
            MCP_CLOSE_SESSION => Sessioned::<mcp::close_session::request::Request>::decode(rest)
                .map(Frame::McpCloseSession)
                .map_err(FrameError::McpParams),
            API => crate::wire::decode::json(rest)
                .map(Frame::Api)
                .map_err(FrameError::Api),
            FILETREE_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::FiletreeCancel).ok_or(FrameError::Cancel),
            READ_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::ReadCancel).ok_or(FrameError::Cancel),
            EXEC_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::ExecCancel).ok_or(FrameError::Cancel),
            TERMINAL_DETACH => crate::wire::cancel::channel_of(bytes).map(Frame::TerminalDetach).ok_or(FrameError::Cancel),
            FRONTEND_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::FrontendCancel).ok_or(FrameError::Cancel),
            API_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::ApiCancel).ok_or(FrameError::Cancel),
            MCP_NOTIFICATIONS_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::McpNotificationsCancel).ok_or(FrameError::Cancel),
            WRITE_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::WriteCancel).ok_or(FrameError::Cancel),
            TRANSFER_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::TransferCancel).ok_or(FrameError::Cancel),
            MEMORY_USAGE => Ok(Frame::MemoryUsage),
            DISK_USAGE => Ok(Frame::DiskUsage),
            AUTHORIZER => authorizer::request::Request::decode(rest).map(Frame::Authorizer).map_err(FrameError::Authorizer),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A tool container run channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's.
    UnknownTag(u8),
    /// The read request did not parse.
    Read(serde_json::Error),
    /// The write request did not parse.
    Write(serde_json::Error),
    /// The transfer request did not parse.
    Transfer(serde_json::Error),
    /// The connection id was not four bytes.
    Postgres(postgres::request::PostgresError),
    /// The civilization connection's id was not four bytes.
    Civilization(civilization::request::CivilizationError),
    /// One of the five MCP exchanges' params, or a close's session,
    /// did not parse.
    ///
    /// One variant for six tags, because they fail the same way and
    /// the tag already said which was meant. Naming each would be five
    /// cases every reader matches and none of them distinguishes
    /// anything a caller could act on.
    McpParams(serde_json::Error),
    /// The exec request did not parse.
    Exec(serde_json::Error),
    /// A terminal request did not parse.
    Terminal(serde_json::Error),
    /// A terminal's stdin held no id.
    TerminalStdin,
    /// The frontend request did not parse.
    Frontend(serde_json::Error),
    /// The API request did not parse.
    Api(serde_json::Error),
    /// The authorizer request did not parse.
    Authorizer(serde_json::Error),
    /// A channel's cancel that held no channel number.
    Cancel,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Cancel => f.write_str("a channel cancel held no channel number"),
            FrameError::Empty => {
                f.write_str("tools run channel request frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown tools run channel request tag {tag}")
            }
            FrameError::Read(error) => {
                write!(f, "read request did not parse: {error}")
            }
            FrameError::Write(error) => {
                write!(f, "write request did not parse: {error}")
            }
            FrameError::Transfer(error) => {
                write!(f, "transfer request did not parse: {error}")
            }
            FrameError::Postgres(error) => write!(f, "{error}"),
            FrameError::Civilization(error) => write!(f, "{error}"),
            FrameError::McpParams(error) => {
                write!(f, "mcp request params did not parse: {error}")
            }
            FrameError::Exec(error) => {
                write!(f, "exec request did not parse: {error}")
            }
            FrameError::Terminal(error) => {
                write!(f, "terminal request did not parse: {error}")
            }
            FrameError::TerminalStdin => f.write_str("terminal stdin held no id"),
            FrameError::Frontend(error) => {
                write!(f, "frontend request did not parse: {error}")
            }
            FrameError::Api(error) => {
                write!(f, "API request did not parse: {error}")
            }
            FrameError::Authorizer(error) => {
                write!(f, "authorizer request did not parse: {error}")
            }
        }
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FrameError::Cancel => None,
            FrameError::Read(error)
            | FrameError::Write(error)
            | FrameError::Transfer(error)
            | FrameError::McpParams(error)
            | FrameError::Exec(error)
            | FrameError::Terminal(error)
            | FrameError::Frontend(error)
            | FrameError::Api(error)
            | FrameError::Authorizer(error) => Some(error),
            FrameError::Postgres(error) => Some(error),
            FrameError::Civilization(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) | FrameError::TerminalStdin => None,
        }
    }
}
