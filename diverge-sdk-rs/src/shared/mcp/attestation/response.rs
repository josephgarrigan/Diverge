//! An answer's `_meta`, as an agent container reads it.

use rmcp::model::MetaObject;

use super::{Error, Tool, read};

/// The `_meta` of an answer an agent container received, read as the
/// [`Tool`] the civilization attested: who answered, with its image, its
/// template and whose it is.
///
/// For agents in agent containers alone: it is the `_meta` of the
/// result of a tool call and of a resource read, of each tool of a
/// tools list, of each resource of a resources list, and of each
/// notification that carry this, and nothing a tool container
/// receives does. A `_meta` without
/// [`KEY`](crate::shared::mcp::KEY) is [`Error::Missing`]; one whose value is not a tool — the agent's
/// kind, or not the type — is [`Error::Invalid`]. Another civilization's
/// tool is no error: it carries the image and the template the civilization
/// that runs it told, as [`Tool`] states.
pub fn response(meta: &MetaObject) -> Result<Tool, Error> {
    read(meta)
}
