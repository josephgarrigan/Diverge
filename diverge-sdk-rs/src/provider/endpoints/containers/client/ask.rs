//! One ask a run scope's provider makes, owned.

use rmcp::model::{CallToolRequestParams, PaginatedRequestParams, ReadResourceRequestParams};

use crate::provider::endpoints::containers::{agents, tools};
use crate::shared::containers::{oci, postgres};
use crate::shared::containers::request::Image;

/// A server-opened channel request on a run scope, with nothing
/// borrowed: what the serving loop hands to a task.
///
/// The two families' `server::channel_request::Frame`s carry the same
/// asks with the same payloads, each family less what its container
/// never asks — the agents family has the five MCP
/// exchanges outward, none of which a tool container ever asks; both
/// have the civilization connection — and borrow from the frame
/// they were decoded from; this is the one owned form both convert
/// into, so the answer to each is written once. Which family it came
/// from does not matter to the answer: the caller's stores, servers
/// and dialer are the same behind either.
#[derive(Debug, Clone)]
pub enum Ask {
    /// A manifest of the scope's image, by digest.
    OciManifest(String),
    /// A blob of the scope's image, by digest.
    OciBlob(String),
    /// Whether the caller holds an image: the image the ask names.
    OciHas(Image),
    /// The proof that the caller holds the scope's image: the platform
    /// manifest's digest when its digest names an index, and the
    /// nonce.
    OciProve(oci::prove::request::Request),
    /// The content of a write this caller started, by its id.
    Write(u32),
    /// A database connection the container opened, by the id the
    /// provider minted, and the scope the container's driver
    /// dialled.
    Postgres(postgres::request::Connect),
    /// A civilization connection the container's program opened, by the id
    /// the provider minted.
    Civilization(u32),
    /// `tools/list`.
    McpListTools(Option<PaginatedRequestParams>),
    /// `resources/list`.
    McpListResources(Option<PaginatedRequestParams>),
    /// `tools/call`.
    McpCallTool(CallToolRequestParams),
    /// `resources/read`.
    McpReadResource(ReadResourceRequestParams),
    /// The servers' notifications, for as long as the channel lives.
    McpNotifications,
}

impl From<agents::run::server::channel_request::Frame> for Ask {
    fn from(frame: agents::run::server::channel_request::Frame) -> Self {
        use agents::run::server::channel_request::Frame;
        match frame {
            Frame::OciManifest(request) => Ask::OciManifest(request.digest),
            Frame::OciBlob(request) => Ask::OciBlob(request.digest),
            Frame::OciHas(request) => Ask::OciHas(request.image),
            Frame::OciProve(request) => Ask::OciProve(request),
            Frame::Write(request) => Ask::Write(request.write_id),
            Frame::Postgres(request) => Ask::Postgres(request),
            Frame::Civilization(request) => Ask::Civilization(request.connection_id),
            Frame::McpListTools(request) => Ask::McpListTools(request.0),
            Frame::McpListResources(request) => Ask::McpListResources(request.0),
            Frame::McpCallTool(request) => Ask::McpCallTool(request.0),
            Frame::McpReadResource(request) => Ask::McpReadResource(request.0),
            Frame::McpNotifications(_) => Ask::McpNotifications,
        }
    }
}

impl From<tools::run::server::channel_request::Frame> for Ask {
    fn from(frame: tools::run::server::channel_request::Frame) -> Self {
        use tools::run::server::channel_request::Frame;
        match frame {
            Frame::OciManifest(request) => Ask::OciManifest(request.digest),
            Frame::OciBlob(request) => Ask::OciBlob(request.digest),
            Frame::OciHas(request) => Ask::OciHas(request.image),
            Frame::OciProve(request) => Ask::OciProve(request),
            Frame::Write(request) => Ask::Write(request.write_id),
            Frame::Postgres(request) => Ask::Postgres(request),
            Frame::Civilization(request) => Ask::Civilization(request.connection_id),
        }
    }
}
