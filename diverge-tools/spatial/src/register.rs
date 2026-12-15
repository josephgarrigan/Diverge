//! `POST /register`: the plane, once, and the one grant the tool asks
//! for.

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::shared::permission::Grant;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::{world, world::Plane};

/// `POST /register`: arguments that are not a plane are `400`; a
/// second registration, whatever it carries, is `409`; otherwise `200`
/// with the one thing the tool declares — a tagging grant over agents,
/// reaching the agents attached to the tool, touching exactly the
/// plane's tags and no others.
///
/// # `"attached"` is the reach, and the tags are the bound
///
/// A tagging grant's `within` takes every reach an ordinary grant
/// over agents does, `"attached"` among them: the agents whose latest
/// registration declares this tool, which are exactly the agents that
/// can call it. So this tool may put `at:nexus-inference-alpha` on an
/// agent that stands on the plane and take it off, it may touch no
/// agent that does not declare the plane, and it may touch no other
/// tag, ever. The tags are the plane's own, named in the arguments,
/// so the declaration is as narrow as the world the template states.
pub async fn register(Json(request): Json<register::request::Request>) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    let arguments: Arguments = match serde_json::from_value(request.arguments) {
        Ok(arguments) => arguments,
        Err(error) => return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error.to_string() })))),
    };
    let plane = match world::register(&arguments) {
        Ok(plane) => plane,
        Err(world::RegisterError::Invalid(error)) => return Err((StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error })))),
        Err(world::RegisterError::Already) => return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "the spatial plane is registered, and it never changes" })))),
    };
    let permissions = match permissions(plane) {
        Ok(permissions) => permissions,
        Err(error) => return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "kind": "permissions", "error": error })))),
    };
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions })))
}

/// The one grant: tagging the agents attached to the tool, with the
/// plane's tags.
fn permissions(plane: &Plane) -> Result<Vec<Grant>, String> {
    let value = json!([{
        "agents": {
            "actions": ["tag", "untag"],
            "within": "attached",
            "tags": plane.tags(),
        }
    }]);
    serde_json::from_value(value).map_err(|error| format!("the declaration does not decode: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::{Building, ServiceKind};
    use diverge_sdk::shared::permission::{self, Tagging, agents::{Permission, Within}};

    /// A plane of two rooms, so a tag set that dropped one is visible.
    fn two_rooms() -> Arguments {
        Arguments {
            buildings: vec![
                Building { slug: "first".to_string(), kind: ServiceKind::InferenceGateway, min: [0.0, 0.0], max: [10.0, 10.0], attendants: Vec::new() },
                Building { slug: "second".to_string(), kind: ServiceKind::ComputeCluster, min: [20.0, 0.0], max: [30.0, 10.0], attendants: Vec::new() },
            ],
            tag_prefix: "at:".to_string(),
        }
    }

    /// The plane's whole authority is tagging: it may put one of the
    /// plane's tags on an agent or take one off, and it may not speak,
    /// list or make. The decoded variant is asserted, not only the JSON
    /// that produced it — a declaration that decoded as some other shape
    /// would be a grant nobody reviewed.
    #[test]
    fn the_declaration_is_tagging_and_untagging_with_the_planes_tags() {
        let world = Plane::of(&two_rooms()).expect("the arguments are a plane");
        let declared = permissions(&world).expect("the declaration decodes");
        let json = serde_json::to_value(&declared).expect("the declaration is JSON");
        assert_eq!(
            json,
            json!([{ "agents": {
                "actions": ["tag", "untag"],
                "within": "attached",
                "tags": ["at:first", "at:second"],
            } }])
        );
        assert_eq!(declared.len(), 1, "one grant and no more");
        match &declared[0] {
            Grant::Agents(Permission::Tags { actions, within, tags }) => {
                assert_eq!(actions, &vec![Tagging::Tag, Tagging::Untag], "tagging, and only tagging");
                assert!(matches!(within, Within::Attached), "the plane's own agents: attached, and never every agent");
                assert_eq!(tags, &permission::Within::Only(vec!["at:first".to_string(), "at:second".to_string()]), "the plane's tags, and no other");
            }
            other => panic!("the plane declares a tagging grant, and this decoded as {other:?}"),
        }
    }
}
