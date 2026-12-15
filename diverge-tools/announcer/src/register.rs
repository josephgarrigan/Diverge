//! `POST /register`: the tags, once, and the one grant they make.

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::shared::permission::Grant;
use serde_json::{Value, json};

use crate::arguments::Arguments;

/// Whether the one registration has happened, and with which tags.
static REGISTERED: std::sync::OnceLock<Arguments> = std::sync::OnceLock::new();

/// `POST /register`: arguments that are not an announcer's are `400`;
/// a second registration is `409`; otherwise `200` with the one thing
/// the tool declares — a message grant over agents, reaching exactly
/// the agents the plane tagged.
///
/// # Why this is the gate
///
/// `{"agents": {"actions": ["message"], "within": {"any_tags": […]}}}` is
/// the whole of the tool's authority: it may send a message to an agent
/// carrying any one of those tags, and to no other agent for any reason.
/// `any_tags`, not `all_tags`: an announcer given two rooms is given
/// them so it may reach either, and a test that wanted every tag would
/// reach nobody standing in one place. The daemon judges it before the message is delivered,
/// and records the refusal. Nothing here decides.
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
    let permissions = match permissions(&arguments) {
        Ok(permissions) => permissions,
        Err(error) => return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "kind": "permissions", "error": error })))),
    };
    if REGISTERED.set(arguments).is_err() {
        return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "the announcer is registered, and it never changes" }))));
    }
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions })))
}

/// The one grant: messaging agents, reaching the tags' agents only.
fn permissions(arguments: &Arguments) -> Result<Vec<Grant>, String> {
    let value = json!([{ "agents": { "actions": ["message"], "within": { "any_tags": arguments.tags } } }]);
    serde_json::from_value(value).map_err(|error| format!("the declaration does not decode: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use diverge_sdk::shared::permission::{Tags, agents::{Over, Permission, Within}};

    /// The one grant is a message, and its reach is a **union**: an
    /// announcer given two rooms may reach either. `all_tags` decodes,
    /// deploys, and then refuses every agent — no agent carries two
    /// places, so the test intersects to nothing — and this asserts the
    /// member is empty for that reason.
    #[test]
    fn the_declaration_is_a_message_over_any_of_the_tags() {
        let arguments = Arguments { tags: vec!["at:first".to_string(), "at:second".to_string()] };
        let declared = permissions(&arguments).expect("the declaration decodes");
        let json = serde_json::to_value(&declared).expect("the declaration is JSON");
        assert_eq!(
            json,
            json!([{ "agents": { "actions": ["message"], "within": { "any_tags": ["at:first", "at:second"] } } }])
        );
        assert_eq!(declared.len(), 1, "one grant and no more");
        match &declared[0] {
            Grant::Agents(Permission::Over { actions, within }) => {
                assert_eq!(actions, &vec![Over::Message], "a message, and nothing else");
                match within {
                    Within::Only(Tags { any_tags, all_tags }) => {
                        assert_eq!(any_tags, &vec!["at:first".to_string(), "at:second".to_string()], "any of the tags: the union");
                        assert!(all_tags.is_empty(), "all_tags would intersect, and reach nobody");
                    }
                    other => panic!("the reach is a tag test, and this decoded as {other:?}"),
                }
            }
            other => panic!("the announcer declares a message grant, and this decoded as {other:?}"),
        }
    }
}
