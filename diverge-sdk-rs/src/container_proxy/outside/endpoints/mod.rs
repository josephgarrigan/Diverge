//! What a provider's server asks of the proxy inside a container:
//! the nine scopes, and the tag table that names them.
//!
//! Each of these is one SCOPE — a request that opens one, whatever
//! channels either side needs inside it, and the answer that comes
//! back on channel `0`.
//!
//! | tag | request |
//! |-----|---------|
//! | `0` | [`agents::begin`] |
//! | `1` | [`tools::begin`] |
//! | `2` | unused |
//! | `3` | [`filesystem::tree`] |
//! | `4` | [`filesystem::read`] |
//! | `5` | [`filesystem::write`] |
//! | `6` | unused |
//! | `7` | [`exec`] |
//! | `8` | [`terminal`] |
//! | `9` | [`frontend`] |
//! | `10` | [`api`] |
//!
//! Eleven. A `begin` leads, one per family, because it is the server's
//! first act on every connection: the scope the proxy's own asks ride —
//! the container's database connections, an agent
//! container's tool calls outward, a tool container's civilization
//! connection — and the family's own exchanges with
//! it. A tree is a scope because it does not end by itself. A read and a write
//! are scopes because each is a stream of its own.
//! An exec is one because a
//! command's output is a stream, and a cancel kills it. A terminal is
//! one because a shell's output is a stream its input rides beside.
//! A frontend request is one because an HTTP body streams both ways,
//! and an API request is one for the same reason.
//!
//! This table is the whole allocation. Each request states its own
//! value and points here, because a value chosen in one module has to
//! be checked against every other, and no module can see the others.
//!
//! [`ClientRequest`] is the same table as a type: one variant per row,
//! in tag order, plus an [`Invalid`](ClientRequest::Invalid) for a
//! payload that is none of them. It is the only place the values meet.
//!
//! # The order the server opens them in
//!
//! `begin` first, before anything else, and exactly once — carrying
//! the arguments. Then
//! trees, reads, writes, execs and the family's own exchanges, as
//! the server pleases, in parallel and in any order.
//! A channel on `begin` is opened, by either side, only after its
//! [`Begun`](agents::begin::server::response::Frame::Begun) has
//! arrived.
//!
//! # What ends
//!
//! Nothing but a finish ends a channel or a scope, however long it
//! has been quiet — the rule the frame layer states, and it holds
//! here. The connection ending is the server gone: every scope on it
//! is over, every channel with them, and nothing is re-asked. There
//! is no second connection to a proxy. The container's life is one
//! connection, and what was in flight when it ended is what was in
//! flight when the container ended.
//!

mod client_request;

pub use client_request::*;

pub mod agents;
pub mod api;
pub mod exec;
pub mod filesystem;
pub mod frontend;
pub mod terminal;
pub mod tools;
