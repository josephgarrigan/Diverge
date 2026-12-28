//! The begin scopes: the server's first act on the connection, one
//! per family, and the scope the proxy's own asks ride.
//!
//! Either begin registers the arguments with the program's own server
//! and answers `Begun` with what the program declared — the
//! dependencies and the permissions, for an agent container, and the
//! permissions, for a tool container. [`agents()`] then starts the
//! queue's driver and serves the family's channels — the image's
//! `/.diverge/DIVERGE.md`, the queue's two verbs, the server's half
//! of each database connection and of each civilization connection — for
//! the connection's life, and
//! [`tools()`] serves the document and the exchanges with
//! the tool container's MCP server. Both publish the scope to every
//! surface inside the
//! container, which is the moment the container's own asks can go
//! out.

mod agents;
mod family;
mod tools;

pub use agents::*;
pub use family::*;
pub use tools::*;
