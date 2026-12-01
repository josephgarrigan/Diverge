//! `POST /register`: the plane, once, and the two grants the page needs.

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::shared::permission::Grant;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::{plane, plane::Plane};

/// `POST /register`: arguments that are not a plane are `400`; a second
/// registration is `409`; otherwise `200` with two grants.
///
/// # The two grants, and why each
///
/// - **`agents: list`, `within: "any"`** — the page must show everyone,
///   and a list is the only door to the tags that say where they are.
/// - **`agents: message`, `within: {"any_tags": [the plane's tags]}`** —
///   the page may speak to anyone standing in any of the plane's rooms,
///   and nowhere else. `any_tags`, not `all_tags`: an agent carries one
///   place, so a test that wanted every tag would reach nobody on a
///   plane of two buildings. The daemon bounds the reach to the plane;
///   the program bounds each message to one room. Narrowing further — one
///   room and no other — takes one announcer per room, whose whole
///   argument is that room's tag.
pub async fn register(Json(request): Json<register::request::Request>) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    let arguments: Arguments = match serde_json::from_value(request.arguments) {
        Ok(arguments) => arguments,
        Err(error) => return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error.to_string() })))),
    };
    let plane = match plane::register(&arguments) {
        Ok(plane) => plane,
        Err(plane::RegisterError::Invalid(error)) => return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error })))),
        Err(plane::RegisterError::Already) => return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "the steward's plane is registered, and it never changes" })))),
    };
    let permissions = match permissions(plane) {
        Ok(permissions) => permissions,
        Err(error) => return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "kind": "permissions", "error": error })))),
    };
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions })))
}

/// The two grants: see the whole plane, speak into a room.
fn permissions(plane: &Plane) -> Result<Vec<Grant>, String> {
    let value = json!([
        { "agents": { "actions": ["list"], "within": "any" } },
        { "agents": { "actions": ["message"], "within": { "any_tags": plane.tags() } } },
    ]);
    serde_json::from_value(value).map_err(|error| format!("the declaration does not decode: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::{Building, ServiceKind};
    use diverge_sdk::shared::permission::{Tags, agents::{Over, Permission, Within}};

    /// A plane of two rooms, so that a reach that intersects can be told
    /// from one that unites: with one room the two are identical, which
    /// is how `all_tags` passed review and then reached nobody.
    fn two_rooms() -> Arguments {
        Arguments {
            buildings: vec![
                Building { slug: "first".to_string(), kind: ServiceKind::InferenceGateway, min: [0.0, 0.0], max: [10.0, 10.0], attendants: Vec::new() },
                Building { slug: "second".to_string(), kind: ServiceKind::ComputeCluster, min: [20.0, 0.0], max: [30.0, 10.0], attendants: Vec::new() },
            ],
            tag_prefix: "at:".to_string(),
        }
    }

    /// Two grants and no more: a list over every agent — the only door to
    /// the tags that say where an agent stands — and a message over
    /// **any** of the plane's rooms. Neither may tag: the page is a
    /// person's view, not a hand on the world.
    #[test]
    fn the_declaration_is_a_list_over_all_and_a_message_over_any_room() {
        let world = Plane::of(&two_rooms()).expect("the arguments are a plane");
        let declared = permissions(&world).expect("the declaration decodes");
        let json = serde_json::to_value(&declared).expect("the declaration is JSON");
        assert_eq!(
            json,
            json!([
                { "agents": { "actions": ["list"], "within": "any" } },
                { "agents": { "actions": ["message"], "within": { "any_tags": ["at:first", "at:second"] } } },
            ])
        );
        assert_eq!(declared.len(), 2, "two grants and no more");
        match &declared[0] {
            Grant::Agents(Permission::Over { actions, within }) => {
                assert_eq!(actions, &vec![Over::List], "a list, and nothing else");
                assert!(matches!(within, Within::Any), "every agent: a list of who stands where");
            }
            other => panic!("the first grant is a list, and this decoded as {other:?}"),
        }
        match &declared[1] {
            Grant::Agents(Permission::Over { actions, within }) => {
                assert_eq!(actions, &vec![Over::Message], "a message, and nothing else");
                match within {
                    Within::Only(Tags { any_tags, all_tags }) => {
                        assert_eq!(any_tags, &vec!["at:first".to_string(), "at:second".to_string()], "any of the rooms: the union");
                        assert!(all_tags.is_empty(), "all_tags would intersect, and reach nobody");
                    }
                    other => panic!("the reach is a tag test, and this decoded as {other:?}"),
                }
            }
            other => panic!("the second grant is a message, and this decoded as {other:?}"),
        }
    }
}
