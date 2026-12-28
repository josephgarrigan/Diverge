//! A requester's command log: every request it put to the civilization.
//!
//! Three kinds of requester put requests to the civilization: an account, a
//! tool's container and an agent's container, each over its own civilization connection. The civilization keeps each request as it
//! decides it — one [`Command`] — in the requester's own book: an
//! account's book holds commands alone, read as a
//! [`logs`](crate::civilization::endpoints::logs) subject of its own; a
//! tool's commands go into its [`tool_log`](crate::civilization::tool_log),
//! beside the calls it was asked; an agent's go into its
//! [`agent_log`](crate::civilization::agent_log), beside its conversation.
//!
//! The rules:
//!
//! 1. One entry per scope request. The channels opened inside a scope —
//!    a cancel, a disconnect, an agents connect's MCP exchanges — are
//!    not commands.
//! 2. `request` is the request's body as sent, `relay` and all, with
//!    every value a credential could be in replaced: the `arguments`
//!    of the template an `agents/templates/create` or a
//!    `tools/templates/create` makes.
//! 3. `allowed` is `false` exactly when the civilization answered the request
//!    with its `Forbidden`; a request let through that then failed — not
//!    found, an error — was allowed. What the request came to is not
//!    kept.
//! 4. The entry is kept when the civilization decides: at the first answer, or
//!    — for a request whose answer is long in coming — the moment it is
//!    let through.
//! 5. A request the civilization could not read is not kept.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod command;
mod item;
mod item_type;
mod item_wrapper;

pub use command::*;
pub use item::*;
pub use item_type::*;
pub use item_wrapper::*;
