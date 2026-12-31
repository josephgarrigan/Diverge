//! The provider's own failures, in the wire's one error shape.

use std::fmt;

use diverge_sdk::shared::error::Error;

/// Something between the provider and the proxy failed: a path that
/// would not open, a socket that died, an answer that would not
/// decode. The proxy is the provider's, so this is the provider's
/// failure, said plainly.
pub(crate) fn proxy(error: impl fmt::Display) -> Error {
    Error(serde_json::json!({
        "kind": "proxy",
        "error": error.to_string(),
    }))
}

/// A caller's content stopped before its finish.
pub(crate) fn content_stopped() -> Error {
    Error(serde_json::json!({
        "kind": "content",
        "error": "the caller's content stopped",
    }))
}

/// The scope ended while its container was being brought up. Nobody
/// is left to be sent it.
pub(crate) fn over() -> Error {
    Error(serde_json::json!({
        "kind": "over",
        "error": "the run was over before its container was up",
    }))
}

/// The container's program ended, with `status`, before it registered.
pub(crate) fn exited(status: i64) -> Error {
    Error(serde_json::json!({
        "kind": "exited",
        "error": format!("the container's program exited with status {status} before it registered"),
    }))
}
