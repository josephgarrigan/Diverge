//! What a client's channel request frame carries for a tool container
//! begin.

use std::error::Error;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::{authorizer, postgres};
use crate::shared::containers::civilization;
use crate::shared::mcp;
use crate::shared::mcp::session::Sessioned;

/// What the server asks the proxy for once a tool container has
/// begun.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own bytes.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`Postgres`](Self::Postgres) |
/// | `1` | unused |
/// | `2` | [`Civilization`](Self::Civilization) |
/// | `3` | [`McpListTools`](Self::McpListTools) |
/// | `4` | [`McpListResources`](Self::McpListResources) |
/// | `5` | [`McpCallTool`](Self::McpCallTool) |
/// | `6` | [`McpReadResource`](Self::McpReadResource) |
/// | `7` | [`McpNotifications`](Self::McpNotifications) |
/// | `8` | unused |
/// | `9` | [`McpCloseSession`](Self::McpCloseSession) |
/// | `10` | [`McpNotificationsCancel`](Self::McpNotificationsCancel) |
/// | `11` | [`Authorizer`](Self::Authorizer) |
///
/// The first two tags are the same in both begin scopes — the second
/// unused in each — so a reader of
/// one is a reader of both; what follows is this family's own
/// exchange, the close of a caller's MCP session, and the question a
/// tool that is an authorizer is asked. All
/// of them reach INTO the container: the last hop of what a caller
/// opened on the provider.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// The server's half of a database connection. Tag `0`.
    ///
    /// Opened once the server has taken the proxy's half, quoting the
    /// same connection; what comes back is everything the container's
    /// driver wrote. See
    /// [`postgres`](crate::shared::containers::postgres) for the pair.
    Postgres(postgres::request::Postgres),
    /// A civilization connection the program opened, by the id the proxy
    /// announced: the server's half of it. Tag `2`.
    ///
    /// What comes back on it is everything the PROGRAM sends, as
    /// [`civilization::client::Frame`](crate::shared::containers::civilization::client::Frame)s;
    /// its finish is the program's socket ended. See
    /// [`civilization`](crate::shared::containers::civilization) for the pair.
    Civilization(civilization::request::Civilization),
    /// What tools the container's server has. Tag `3`.
    ///
    /// The family's own exchange, and the first of five: the caller
    /// speaking to the MCP server inside, each of the exchanges in
    /// [`shared::mcp`](crate::shared::mcp) on a channel of its own,
    /// answered by the container's own server — each
    /// [`Sessioned`]: on the session of the caller it names, which the
    /// proxy opens on its first exchange, as
    /// [`session`](crate::shared::mcp::session) states.
    McpListTools(Sessioned<mcp::list_tools::request::Request>),
    /// What resources it has. Tag `4`.
    McpListResources(Sessioned<mcp::list_resources::request::Request>),
    /// Run one of its tools. Tag `5`.
    McpCallTool(Sessioned<mcp::call_tool::request::Request>),
    /// Read one of its resources. Tag `6`.
    McpReadResource(Sessioned<mcp::read_resource::request::Request>),
    /// Everything it says on its own account, on the session named.
    /// Tag `7`.
    ///
    /// Carries the session alone, and answers for as long as the
    /// channel lives with what the server sends on that session.
    McpNotifications(Sessioned<mcp::notifications::request::Request>),
    /// The session named, closed. Tag `9`.
    ///
    /// The last hop of the caller's close. The rules:
    ///
    /// 1. The proxy removes the session under the caller's
    ///    [`key`](crate::shared::mcp::session::key) and closes it: its
    ///    client cancelled, nothing dialled on it again, an exchange
    ///    already holding the client finishing on it, and a
    ///    notifications channel on it ending with its channel.
    /// 2. It answers once — by a
    ///    [`close_session::response::Frame`](crate::shared::mcp::close_session::response::Frame)
    ///    — and then the finish: `Closed` once the session is removed,
    ///    and `Closed` for a key with no session open.
    /// 3. It is not the container's activity: it marks the container
    ///    neither active nor inactive.
    /// 4. The caller's next exchange on the same key, if one comes,
    ///    makes a new session, as a first exchange does.
    McpCloseSession(Sessioned<mcp::close_session::request::Request>),
    /// Stop a stream of notifications. Tag `10`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`McpNotifications`](Self::McpNotifications): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The proxy acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    McpNotificationsCancel(u32),
    /// Ask the program whether a request is authorized. Tag `11`.
    ///
    /// The last hop of the question: the proxy puts it to the program on
    /// `POST /authorizer`, and answers once, by an
    /// [`authorizer::response::Frame`](crate::shared::containers::authorizer::response::Frame),
    /// and then the finish. It marks the container neither active nor
    /// inactive. See [`authorizer`](crate::shared::containers::authorizer).
    Authorizer(authorizer::request::Request),
}

/// Tag for [`Frame::Postgres`].
const POSTGRES: u8 = 0;

/// Tag for [`Frame::Civilization`].
const CIVILIZATION: u8 = 2;

/// Tag for [`Frame::McpListTools`].
const MCP_LIST_TOOLS: u8 = 3;

/// Tag for [`Frame::McpListResources`].
const MCP_LIST_RESOURCES: u8 = 4;

/// Tag for [`Frame::McpCallTool`].
const MCP_CALL_TOOL: u8 = 5;

/// Tag for [`Frame::McpReadResource`].
const MCP_READ_RESOURCE: u8 = 6;

/// Tag for [`Frame::McpNotifications`].
const MCP_NOTIFICATIONS: u8 = 7;

/// Tag for [`Frame::McpCloseSession`].
const MCP_CLOSE_SESSION: u8 = 9;

/// Tag for [`Frame::McpNotificationsCancel`].
const MCP_NOTIFICATIONS_CANCEL: u8 = 10;

/// Tag for [`Frame::Authorizer`].
const AUTHORIZER: u8 = 11;

/// What the request says of cancels: its scope has none — a tool's
/// begin ends with its connection — and a stream of notifications is
/// stopped by a cancel of its own.
pub const CANCELS: crate::wire::cancel::Cancels = crate::wire::cancel::Cancels::NONE.with_channels(&[(MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL)]);

impl Encode for Frame {
    /// The ordinary JSON failure, from whichever ask has one.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Postgres(request) => {
                out.extend_from_slice(&[POSTGRES]);
                // Its error is `Infallible`, and an empty match on one
                // is how you say so: there is no value to handle.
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
            Frame::McpCloseSession(request) => {
                out.extend_from_slice(&[MCP_CLOSE_SESSION]);
                request.encode(out)
            }
            Frame::McpNotificationsCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(MCP_NOTIFICATIONS_CANCEL, *channel));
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
            MCP_CLOSE_SESSION => Sessioned::<mcp::close_session::request::Request>::decode(rest)
                .map(Frame::McpCloseSession)
                .map_err(FrameError::McpParams),
            MCP_NOTIFICATIONS_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::McpNotificationsCancel).ok_or(FrameError::Cancel),
            AUTHORIZER => authorizer::request::Request::decode(rest).map(Frame::Authorizer).map_err(FrameError::Authorizer),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A tools begin channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's.
    UnknownTag(u8),
    /// The connection id was not four bytes.
    Postgres(postgres::request::PostgresError),
    /// The civilization connection's id was not four bytes.
    Civilization(civilization::request::CivilizationError),
    /// One of the five MCP exchanges' params, or a close's session,
    /// did not parse.
    ///
    /// One variant for six tags, because they fail the same way and
    /// the tag already said which was meant.
    McpParams(serde_json::Error),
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
                f.write_str("tools begin channel request frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown tools begin channel request tag {tag}")
            }
            FrameError::Postgres(error) => write!(f, "{error}"),
            FrameError::Civilization(error) => write!(f, "{error}"),
            FrameError::McpParams(error) => {
                write!(f, "mcp request params did not parse: {error}")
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
            FrameError::McpParams(error) | FrameError::Authorizer(error) => Some(error),
            FrameError::Postgres(error) => Some(error),
            FrameError::Civilization(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
