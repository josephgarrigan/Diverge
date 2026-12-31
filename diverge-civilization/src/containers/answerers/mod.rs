//! The four kinds of ask a provider makes on a run scope, answered.
//!
//! One type, [`Answerer`], is every one of the provider client's
//! answerer traits for one run: it holds what the asks need — the
//! civilization, which container, the served tools, what is in flight — and each trait's impl is
//! one file: the `/civilization` pair,
//! served by the same session a socket gets; MCP, the served tools
//! merged; OCI, answered from the other providers
//! connected — the civilization holds no image itself, and finds a provider
//! that does, see [`images`](crate::containers::images); and
//! Postgres, the container's database connections.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod answerer;
mod civilization;
mod mcp;
mod oci;
mod postgres;

pub use answerer::*;
