//! What the container scopes' handlers share.
//!
//! The two runs deploy a container and are alike in everything after:
//! the container's proxy is spoken to over one
//! WebSocket in the frames of
//! [`container_proxy_endpoints`](diverge_sdk::container_proxy::outside),
//! with this end as that wire's client; every channel the proxy opens
//! is carried to the caller; every channel the caller opens is served
//! against the proxy. Written once here, and each scope's `handle`
//! wraps it:
//!
//! - `setup`, the ORDERED preparation of a run: the registry told to
//!   serve the caller's manifests and blobs; the deploy, with the
//!   caller's help at hand and the source the deployer's; the one
//!   connection to the proxy, and on it the family's `begin` —
//!   carrying the arguments, the template, which record of it the container is and the image, answered with what the container
//!   declared: its dependencies and its permissions — and then
//!   the container registered with the caller —
//!   those dependencies deployed, those permissions held. Nothing the caller
//!   opens is read until all of it is done and the id is out.
//! - `relay`, the proxy's asks — the channels it opens on `begin`,
//!   and off the begin's main
//!   stream the agent's chunks or the tool's activity — each carried
//!   to the caller and its answer carried back on the proxy's own
//!   channel, every one on a task of its own.
//! - `serve`, the channels the caller opens — a tree, a read, a
//!   write, a transfer into another container, its half of a
//!   database connection,
//!   and the family's own
//!   exchange — each served against the proxy on a task of its own,
//!   read off the scope by one loop that also hears the cancel, the
//!   container leaving, and the caller going away.
//! - `Run`, what those tasks share: the scope, the connection to the
//!   proxy, the begin scope on it, the tasks themselves, the database
//!   pairs in flight, and the signals that the
//!   container is gone and that the run is ending.
//! - `Family` and `Runs`, what a scope supplies to all of that: its
//!   frame types, since the two scopes' frames are byte-identical
//!   and distinct types, and how its container begins.

pub(crate) mod begin;
pub(crate) mod encoded;
pub(crate) mod family;
pub(crate) mod handler;
pub(crate) mod meter;
pub(crate) mod own;
pub(crate) mod pairs;
pub(crate) mod relay;
pub(crate) mod render;
pub(crate) mod run;
pub(crate) mod serve;
pub(crate) mod setup;
