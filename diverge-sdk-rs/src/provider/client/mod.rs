//! The caller half of the provider protocol: what a caller supplies.
//!
//! Requests, and answers. A caller opens scopes and channels through
//! the frame-level [`client`](crate::wire::client) — every endpoint's
//! `client::execute` performs one exchange rather than describing it
//! — and a provider opens channels back into it for the things it
//! cannot reach itself, which the caller answers through the traits
//! here. Every endpoint has its executor:
//! `info` and `capacity` collapse into a call; the two
//! `containers` runs hand back a handle that holds the container's
//! life.
//!
//! # Answering what the far end asks
//!
//! While a container runs, its provider opens channels into the
//! caller for what lives with the caller, and a caller supplies one
//! answerer per kind, assembled in an [`Answerers`]:
//!
//! | trait | answers |
//! |-------|---------|
//! | [`OciStore`] | whether the caller holds an image, under what name, its manifests and blobs, and the proof that it holds it |
//! | [`Registrar`] | the container's registration: the dependencies it declared, each a tool container, run; the permissions it holds |
//! | [`PostgresDialer`] | the container's database connections |
//! | [`Civilization`] | the frames of the container's civilization connection, answered by the civilization's session for it |
//! | [`McpServer`] | the container's tool calls outward |
//!
//! Each answers in the wire's own vocabulary — an absence is the
//! empty finish, a refusal the frame that says so — so none carries
//! an error type of its own. The executors under
//! [`containers`](crate::provider::endpoints::containers) read every
//! ask off the scope, decode it, and answer it on a task of its own
//! through these.

mod answerers;
mod civilization;
mod mcp_server;
mod oci_store;
mod postgres_dialer;
mod registrar;

pub use answerers::*;
pub use civilization::*;
pub use mcp_server::*;
pub use oci_store::*;
pub use postgres_dialer::*;
pub use registrar::*;
