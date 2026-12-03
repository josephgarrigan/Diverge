//! `POST /register`: the arguments, once, and the one thing the tool
//! declares to the daemon.

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::shared::permission::Grant;
use serde_json::{Value, json};

use crate::arguments::Arguments;

/// Whether the one registration has happened, and with which domain.
static REGISTERED: std::sync::OnceLock<Arguments> = std::sync::OnceLock::new();

/// The arguments the one registration carried, if it has happened. The
/// domain is the corpus's, so a tool call before a registration has
/// nothing to admit under.
pub fn registered() -> Option<&'static Arguments> {
    REGISTERED.get()
}

/// `POST /register`: arguments that are not a corpus's are `400`, and
/// told what they got wrong; a second registration is `409`; otherwise
/// `200` with the one thing the tool declares.
///
/// # The declaration is nothing, and that is the design
///
/// The corpus asks the daemon for **no grant at all**. Every record it
/// keeps is in its own `template` compartment, reached through the
/// proxy beside it — never through the daemon — so there is no other
/// participant's record for it to touch and nothing for the daemon to
/// judge on its behalf.
///
/// That is a capability binding, stated declaratively and as the empty
/// set: a tool's authority is what its document declares, and this one
/// declares that it reaches nobody. A later version that routes a
/// review to the agents that declared it adds exactly one grant, and
/// the shape is `{"agents": {"actions": ["list"], "within":
/// "attached"}}` — its own agents, and no others. Until then, the
/// absence is the claim, and `permissions()` is asserted empty.
///
/// # Why admission is not access
///
/// What this tool refuses is what its own corpus accepts: a body that
/// hashes to the head is `unchanged`, and a determination is appended
/// rather than edited. The daemon is not asked and does not judge it,
/// because no other participant's state changes. Access — who may call
/// this tool at all — is the daemon's, judged on every call from the
/// grants this document declares.
pub async fn register(Json(request): Json<register::request::Request>) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    let arguments: Arguments = match serde_json::from_value(request.arguments) {
        Ok(arguments) => arguments,
        Err(error) => return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error.to_string() })))),
    };
    // The arguments are read before the registration is refused, so a
    // caller that got them wrong is told what it got wrong.
    if let Err(error) = arguments.checked() {
        return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error }))));
    }
    let permissions = match permissions() {
        Ok(permissions) => permissions,
        Err(error) => return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "kind": "permissions", "error": error })))),
    };
    if REGISTERED.set(arguments).is_err() {
        return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "the corpus is registered, and it never changes" }))));
    }
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions })))
}

/// The one thing declared: nothing.
fn permissions() -> Result<Vec<Grant>, String> {
    let value = json!([]);
    serde_json::from_value(value).map_err(|error| format!("the declaration does not decode: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The declaration is the empty set, and it decodes as the daemon
    /// reads a declaration — a grant nobody reviewed would be a
    /// capability nobody meant.
    #[test]
    fn the_declaration_is_empty_and_decodes() {
        let declared = permissions().expect("the declaration decodes");
        assert!(declared.is_empty(), "the corpus reaches no other participant's record");
        let round_tripped: Vec<Grant> = serde_json::from_value(serde_json::to_value(&declared).expect("the declaration is JSON"))
            .expect("the daemon reads it as a declaration");
        assert!(round_tripped.is_empty(), "still empty after the round trip");
    }

    /// A domain is refused before a second registration is, so a caller
    /// that got the arguments wrong learns that, not "already
    /// registered".
    #[test]
    fn the_domain_is_checked_before_the_registration_is() {
        let bad: Arguments = serde_json::from_value(serde_json::json!({ "domain": "KB" })).expect("the arguments decode");
        assert!(bad.checked().is_err());
    }
}
