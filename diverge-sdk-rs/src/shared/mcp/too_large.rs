//! The MCP error for what is over the limit.

use rmcp::ErrorData;

/// What an exchange is answered with where what it carries is over
/// [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE), `what` being that: the
/// tool's answer, the arguments. The same words whoever finds it.
pub fn too_large(what: &str) -> ErrorData {
    ErrorData::internal_error(format!("{what} is over {} bytes", crate::MAX_VALUE_SIZE), None)
}
