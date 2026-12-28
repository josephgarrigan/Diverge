//! The program's side: what the program beside the proxy dials, on
//! the loopback, and what each becomes on the begin scope.
//!
//! The civilization protocol as a WebSocket at `/civilization`, either kind of
//! container's, an agent's and a tool's alike; a compliant MCP server
//! at `/mcp` for an agent container; `/autonomous`, an agent
//! container's ask for a run of its own, which becomes no channel but
//! the driver's next run; and a pgwire listener per scope, each a
//! database to the program's driver. None of them changes with the
//! wire outside: each is the proxy's own ask, a channel on the begin
//! scope, and its answer handed back untouched; what a family does
//! not have answers the program that it has none.

pub mod autonomous;
pub mod civilization;
pub mod pairs;
pub mod mcp;
pub mod postgres;
