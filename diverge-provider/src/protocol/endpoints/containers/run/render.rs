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

/// The caller did not answer the ask to register the container — its
/// dependencies deployed, its permissions held: a finish with
/// nothing before it, or a caller gone.
pub(crate) fn registration_unserved() -> Error {
    Error(serde_json::json!({
        "kind": "registration",
        "error": "the caller did not register the container",
    }))
}

/// The registration ask could not be written, or its answer could
/// not be read: `error` is the encoder's or the decoder's word.
pub(crate) fn registration_failed(error: impl fmt::Display) -> Error {
    Error(serde_json::json!({
        "kind": "registration",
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
