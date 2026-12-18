//! One-time tool registration and daemon permission grants.

use std::sync::OnceLock;

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::daemon::{key, reference};
use diverge_sdk::shared::containers::request::Which;
use diverge_sdk::shared::permission::{Grant, agents, agents_templates, tools};
use serde_json::{Value, json};

use crate::arguments::Arguments;

struct Registered {
    agent: String,
    own: reference::Tool,
}

static REGISTERED: OnceLock<Registered> = OnceLock::new();

pub fn agent() -> Option<&'static str> {
    REGISTERED.get().map(|r| r.agent.as_str())
}

pub fn own() -> Option<&'static reference::Tool> {
    REGISTERED.get().map(|r| &r.own)
}

fn permissions() -> Vec<Grant> {
    vec![
        Grant::Agents(agents::Permission::Over {
            actions: vec![agents::Over::Get, agents::Over::List, agents::Over::Connect],
            within: agents::Within::Attached,
        }),
        Grant::AgentsTemplates(agents_templates::Permission::Over {
            actions: vec![agents_templates::Over::Get, agents_templates::Over::Arguments],
            within: agents_templates::Within::Attached,
        }),
        Grant::Tools(tools::Permission::Over {
            actions: vec![tools::Over::Get],
            within: tools::Within::Itself,
        }),
    ]
}

fn refused(kind: &str, error: &str) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "kind": kind, "error": error })),
    )
}

pub async fn register(
    Json(request): Json<register::request::Request>,
) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    let arguments = serde_json::from_value::<Arguments>(request.arguments)
        .map_err(|error| refused("arguments", &error.to_string()))?;
    if arguments.account_name.is_empty() {
        return Err(refused(
            "arguments",
            "`account_name` is required, and is not empty",
        ));
    }
    if arguments.agent.is_empty() {
        return Err(refused("arguments", "`agent` is required, and is not empty"));
    }
    let Which::Owner(key::Owner::Template) = request.which else {
        return Err(refused(
            "owner",
            "the tool is its template's, and this registration says otherwise",
        ));
    };
    let own = reference::Tool {
        template: request.template,
        owner: reference::Owner::Template,
    };
    if REGISTERED
        .set(Registered {
            agent: arguments.agent,
            own,
        })
        .is_err()
    {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({
                "kind": "registered",
                "error": "the tool is registered, and it never changes"
            })),
        ));
    }
    Ok((
        StatusCode::OK,
        Json(Response {
            dependencies: Vec::new(),
            permissions: permissions(),
        }),
    ))
}
