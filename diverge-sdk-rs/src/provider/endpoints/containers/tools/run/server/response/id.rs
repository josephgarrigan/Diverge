//! A tool container's id, and its server's name.

use serde::{Deserialize, Serialize};

use crate::shared::containers::response::Source;

/// What the provider decided to call this tool container, where its
/// image came from, and what the MCP server inside it calls itself.
///
/// The first two members are an agent container's
/// [`Id`](crate::shared::containers::response::Id), member for member.
/// The third is a tool container's alone: an agent container serves no
/// MCP server of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Id {
    /// The id itself: opaque, the provider's to mint, and the one
    /// thing that names this container anywhere else. See
    /// [`Id::id`](crate::shared::containers::response::Id::id).
    pub id: String,
    /// Where the provider took the container's image from. See
    /// [`Source`].
    pub source: Source,
    /// The name the container's MCP server gives itself: its
    /// `serverInfo.name`, as the proxy read it when the container's
    /// program registered — see
    /// [`Registered`](crate::container_proxy::outside::endpoints::tools::begin::server::response::Registered).
    /// The provider carries it as the proxy said it, and reads nothing
    /// of it. A caller that merges this tool's list into an agent's
    /// names it under this, folded: see
    /// [`fold`](crate::shared::mcp::prefix::fold).
    pub name: String,
}
