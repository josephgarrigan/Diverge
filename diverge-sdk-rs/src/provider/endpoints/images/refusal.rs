//! The refusal the handlers answer on their own, without asking the
//! manager: a digest the caller owns no image by.

use serde_json::json;

use crate::shared::error::Error;

/// The error for a digest the caller owns no image by: the manager
/// answered [`None`].
///
/// ```json
/// {"kind":"image","error":"no image `sha256:…` in the Store"}
/// ```
pub fn unknown(digest: &str) -> Error {
    Error(json!({
        "kind": "image",
        "error": format!("no image `{digest}` in the Store"),
    }))
}
