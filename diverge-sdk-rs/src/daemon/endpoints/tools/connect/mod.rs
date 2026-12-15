//! Serving a tool the daemon runs to a client or another daemon: the
//! scope that daemon's agents reach the tool through, over the daemon
//! connection.
//!
//! A client — another daemon, come through a provider as a client of
//! this one, or any other requester the grants reach: an account, an
//! agent's container or a tool's — names a tool of this daemon, by its
//! template and its owner; the daemon
//! starts its container if it does not run, holds it while the scope
//! is open, and answers exactly one response, that it is connected;
//! then the scope stays open, and the client opens channels on it:
//! one per MCP exchange — the five of
//! [`shared::mcp`](crate::shared::mcp), each answered by the tool's
//! server inside the container, the four that answer once with one
//! channel response and the finish, the notifications with one per
//! notification until the scope ends — and the disconnect, which ends
//! the scope. The finish follows the disconnect, the tool's run
//! ending, however it ends, or the client's connection ending. Or the
//! daemon answers that no tool is the one named,
//! forbidden, or that it failed, and finishes.
//!
//! # Which tools
//!
//! Any tool of this daemon: lazy or eager, an agent's own or nobody's
//! in particular. The rules:
//!
//! 1. **A connect makes no tool.** A tool is there because an agent
//!    declares it or lists it: a template no agent has under the owner
//!    named is `NotFound`, whether or not the template is on record.
//! 2. **Another daemon's tool is not served on.** One an agent here
//!    lists from another daemon is served by its own daemon, whose
//!    connect this daemon opens: naming one is `NotFound`.
//!
//! # The scope holds the tool
//!
//! While the scope is open the tool is held by it, with or without an
//! exchange in flight, as it is by an
//! active agent that has it: it does not stop while the scope is
//! open unless its container ends, and a scope opened
//! on a tool already running is a use of it. An eager tool is held by
//! a scope exactly as a lazy one is. The rules:
//!
//! 1. **The scope keeps the tool there.** A tool that the last agent
//!    stops declaring and listing while a scope is open on it is not
//!    deleted until the last such scope ends, and is deleted then.
//! 2. **Its owner's delete ends the scope.** A tool an agent owns goes
//!    with that agent's delete, whatever is connected to it: the scope
//!    finishes.
//!
//! What the client sends in
//! a request's `_meta` reaches the tool as sent; what the tool answers
//! is attested by this daemon under `_meta`, as every answer of its
//! own containers is, and the client passes that on.
//!
//! # Who the tool is told is calling
//!
//! Every exchange is stamped with the
//! [`Caller`](crate::shared::mcp::attestation::Caller) as this daemon
//! attests whoever opened the scope: an account as a `client`, an
//! agent's container as the `agent` it is, a tool's container as a
//! `tool`. A client's and a tool's scope is one MCP session in the
//! tool, closed when the scope ends. An agent's is the session its
//! own calls into the tool ride, which the scope's end does not
//! close.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question and the channels are in [`client`] — and the daemon
//! answers, so the answers are in [`server`]. Neither side holds both
//! halves of the exchange.

pub mod client;
pub mod server;
