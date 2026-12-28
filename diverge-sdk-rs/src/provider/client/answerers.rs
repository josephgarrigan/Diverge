//! Everything a caller answers a running container with, in one
//! value.

use std::sync::Arc;

/// The five things a provider opens channels back into a caller for
/// while a container runs, assembled once.
///
/// A run executor takes one of these and answers every server-opened
/// channel through it: the image's pieces from [`oci`](Self::oci), the
/// container's registration — its dependencies deployed, its
/// permissions held — from [`registrar`](Self::registrar), the container's
/// database connections through [`postgres`](Self::postgres), its
/// civilization connection through [`civilization`](Self::civilization), and its
/// tool calls through [`mcp`](Self::mcp). Each is an [`Arc`], because every ask is
/// answered on a task of its own — answers may be given in any order,
/// and an agent making several calls at once is the ordinary case —
/// and the five are cloned into as many tasks as there are asks.
///
/// The type parameters are the five traits of this module, bound
/// where an executor takes the value; the struct itself binds nothing,
/// so it can be built and moved around without naming them. A caller
/// that serves nothing of a kind implements that trait as the empty
/// answer: `None`, a denial, an empty stream, an error.
#[derive(Debug)]
pub struct Answerers<O, T, P, D, M> {
    /// Whether the caller holds an image, and under what name, its
    /// manifests and blobs, and the proof that it holds it
    /// ([`OciStore`](super::OciStore)).
    pub oci: Arc<O>,
    /// The container's registration: its dependencies run, its
    /// permissions held ([`Registrar`](super::Registrar)).
    pub registrar: Arc<T>,
    /// The database the container dials
    /// ([`PostgresDialer`](super::PostgresDialer)).
    pub postgres: Arc<P>,
    /// The frames of the container's civilization connection
    /// ([`Civilization`](super::Civilization)).
    pub civilization: Arc<D>,
    /// The MCP servers the container calls
    /// ([`McpServer`](super::McpServer)).
    pub mcp: Arc<M>,
}

impl<O, T, P, D, M> Clone for Answerers<O, T, P, D, M> {
    fn clone(&self) -> Self {
        Answerers {
            oci: Arc::clone(&self.oci),
            registrar: Arc::clone(&self.registrar),
            postgres: Arc::clone(&self.postgres),
            civilization: Arc::clone(&self.civilization),
            mcp: Arc::clone(&self.mcp),
        }
    }
}
