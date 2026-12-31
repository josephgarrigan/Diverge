//! A requester's command log: every request it put to the civilization.
//!
//! Three kinds of requester put requests to the civilization: an account, a
//! tool's container and an agent's container, each over its own civilization connection. The civilization keeps each request once
//! it is authorized or refused — one [`Command`] — in the requester's own book: an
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
//! 3. `authorizer` is what authorized or refused the request: the
//!    account's own, or that of the template the container was made from.
//!    For an administrator it is `"admin"`, whatever the account names.
//! 4. `authorized` is `false` exactly when the request was not let
//!    through, and `authorizer_error` is there exactly when that is
//!    because the authorizer gave no answer, and says why: the request was
//!    answered `UnauthorizedWithError`, or its requester left before the
//!    authorizer answered, and nobody was there to be answered. What the
//!    authorizer said with a refusal is `authorizer_message`, there only
//!    where it said something. A
//!    request that was authorized and then failed — not found, an error —
//!    was authorized. What the request came to is not kept, nor whether
//!    its requester was there to be told.
//! 5. The entry is kept once the authorizer has answered, has failed to,
//!    or is waited for no longer, before the request is served. A request
//!    still waiting for its authorizer is not in the log.
//! 6. The authorizer's own log holds nothing of the question.
//! 7. A request the civilization could not read is not kept.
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
