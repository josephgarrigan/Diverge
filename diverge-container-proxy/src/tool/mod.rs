//! The tool container's own MCP server, called.
//!
//! A tool container's entrypoint is an MCP server on the loopback —
//! Streamable HTTP at `/mcp`, on the port
//! [`port()`](diverge_sdk::container_proxy::inside::port) reads, beside the
//! `/register` that
//! [`program`](crate::program) makes, what the arguments may be being
//! the image's `/.diverge/DIVERGE.md`, which [`info`](crate::info) reads from
//! the container and asks of no program —
//! and each channel the server opens on a tool container's begin
//! scope is one exchange with it, answered in the wire's own frame.
//! The proxy opens these sessions only for a tool container's begin,
//! which is the server's to open. The rules:
//!
//! 1. Every exchange names its caller's session
//!    ([`session`](diverge_sdk::shared::mcp::session)), and goes to
//!    that session's client ([`Sessions`]). A session is made on its
//!    caller's first exchange of any kind, notifications included, and
//!    its client dialled then: by `server/discover` on the protocol
//!    version `2026-07-28`, which has no `initialize`, or else by an
//!    `initialize` on `2025-11-25` carrying the caller under `_meta`;
//!    on either, every exchange carries the caller, so the server
//!    knows who is on the other end.
//! 2. A notifications channel hears what the server sends on its own
//!    session, and nothing sent on another.
//! 3. A session lives until it is closed, or until nothing holds it
//!    and its client is gone ([`Sessions`]' rules); its client is
//!    re-dialled, in the same way, when its transport dies,
//!    and a closed session is dialled no more. Nothing else of the
//!    server's is kept.
//! 4. A session is closed by its caller's side, on a channel of its
//!    own ([`close_session()`]): removed under its caller's key and
//!    answered `Closed`, a key with no session `Closed` as well.
//! 5. One session is no caller's: the one the begin asks the server's
//!    name on ([`name()`]), dialled once, when the program has
//!    registered, and closed as soon as it has answered.
//! 6. One exchange is no session's and no MCP: the question an
//!    authorizer is asked ([`authorizer()`]), put to the program on its
//!    own path.
//!
//! The four exchanges that reach the server — list-tools,
//! list-resources, call-tool, read-resource — are the container's
//! activity: the first in flight is `Active` on the begin scope's
//! main stream, the last out is `Inactive`: see [`Activity`].
//! Notifications are not activity: a nudge, not an exchange; nor is a
//! close, which reaches no server.

mod activity;
mod attesting;
mod authorizer;
mod call_tool;
mod client;
mod close_session;
mod list_resources;
mod list_tools;
mod name;
mod notifications;
mod read_resource;
mod session;
mod sessions;
mod version;

pub use activity::*;
pub use attesting::*;
pub use authorizer::*;
pub use call_tool::*;
pub use client::*;
pub use close_session::*;
pub use list_resources::*;
pub use list_tools::*;
pub use name::*;
pub use notifications::*;
pub use read_resource::*;
pub use session::*;
pub use sessions::*;
