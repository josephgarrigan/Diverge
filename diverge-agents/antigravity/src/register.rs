//! `POST /register` for `diverge-agent-antigravity`.
//!
//! Declares the shared `diverge-tool-antigravity` template dependency and starts
//! the long-lived watch pump bridging the Antigravity GUI into Diverge runs.

use std::sync::OnceLock;

use axum::Json;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register::{request::Request, response::Response};
use diverge_sdk::daemon::expose::{Door, Expose};
use diverge_sdk::daemon::reference::{Owner, Tool};
use diverge_sdk::shared::canonical;
use diverge_sdk::shared::containers::dependencies::Template;
use diverge_sdk::shared::containers::request::{Image, Reference};
use diverge_sdk::shared::permission::{Grant, tools};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::arguments::Arguments;

const DEFAULT_REGISTRY: &str = "registry.diverge.network";
const DEFAULT_TOOL_NAME: &str = "diverge/antigravity-tool";

struct Registered {
    tool: Tool,
    agent_name: String,
}

static REGISTERED: OnceLock<Registered> = OnceLock::new();

pub fn tool() -> Option<&'static Tool> {
    REGISTERED.get().map(|registered| &registered.tool)
}

pub fn agent_name() -> Option<&'static str> {
    REGISTERED
        .get()
        .map(|registered| registered.agent_name.as_str())
}

type Refusal = (StatusCode, Json<Value>);

fn refused(status: StatusCode, kind: &str, error: &str) -> Refusal {
    (
        status,
        Json(json!({ "kind": kind, "error": error })),
    )
}

fn resolve_tool_image(override_image: Option<Image>) -> Result<Image, Refusal> {
    match override_image {
        Some(image) => {
            if image.digest.trim().is_empty() {
                return Err(refused(
                    StatusCode::BAD_REQUEST,
                    "arguments",
                    "tool_image.digest must not be empty",
                ));
            }
            Ok(image)
        }
        None => match option_env!("TOOL_IMAGE_DIGEST").filter(|digest| !digest.trim().is_empty()) {
            Some(digest) => Ok(Image {
                digest: digest.to_string(),
                references: vec![Reference {
                    registry: DEFAULT_REGISTRY.to_string(),
                    name: DEFAULT_TOOL_NAME.to_string(),
                }],
            }),
            None => Err(refused(
                StatusCode::BAD_REQUEST,
                "arguments",
                "tool_image is required unless built with TOOL_IMAGE_DIGEST",
            )),
        },
    }
}

fn build_tool_template(
    tool_image: Image,
    account_name: &str,
    agent_digest: &str,
    provider: diverge_sdk::shared::Identity,
) -> Template {
    Template {
        image: tool_image,
        extra_memory: 0,
        extra_disk: 0,
        arguments: json!({
            "account_name": account_name,
            "agent": agent_digest,
        }),
        provider: None,
        fuse_file_mounts: Vec::new(),
        fuse_directory_mounts: Vec::new(),
        agent_fuse_file_mounts: Vec::new(),
        agent_fuse_directory_mounts: Vec::new(),
        expose: vec![Expose {
            door: Door::Api,
            provider: Some(provider),
            path: None,
        }],
    }
}

fn template_id(template: &Template) -> Result<String, Refusal> {
    let bytes = canonical::bytes(&template.hashed()).map_err(|error| {
        refused(
            StatusCode::INTERNAL_SERVER_ERROR,
            "template",
            &format!("failed to encode tool template for hashing: {error}"),
        )
    })?;
    Ok(hex::encode(Sha256::digest(&bytes)))
}

pub async fn register(Json(request): Json<Request>) -> Result<Json<Response>, Refusal> {
    let arguments: Arguments = serde_json::from_value(request.arguments).map_err(|error| {
        refused(
            StatusCode::BAD_REQUEST,
            "arguments",
            &format!("invalid arguments: {error}"),
        )
    })?;

    if arguments.account_name.trim().is_empty() {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "arguments",
            "account_name must not be empty",
        ));
    }
    if arguments.agent_name.trim().is_empty() {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "arguments",
            "agent_name must not be empty",
        ));
    }

    let tool_image = resolve_tool_image(arguments.tool_image)?;
    let template = build_tool_template(
        tool_image,
        &arguments.account_name,
        &request.image.digest,
        arguments.provider,
    );
    let template_hash = template_id(&template)?;
    let tool_ref = Tool {
        template: template_hash,
        owner: Owner::Template,
    };

    if REGISTERED
        .set(Registered {
            tool: tool_ref,
            agent_name: arguments.agent_name,
        })
        .is_err()
    {
        return Err(refused(
            StatusCode::CONFLICT,
            "registered",
            "agent is already registered",
        ));
    }

    tokio::spawn(crate::pump::pump());

    let mut permissions = vec![Grant::Tools(tools::Permission::Over {
        actions: vec![tools::Over::Api],
        within: tools::Within::Attached,
    })];
    permissions.extend(arguments.requests.into_iter().map(Grant::from));

    Ok(Json(Response {
        dependencies: vec![template],
        permissions,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_hash_is_deterministic_and_uses_template_owner() {
        let image_a = Image {
            digest: "sha256:0123456789abcdef".to_string(),
            references: vec![Reference {
                registry: "registry.example.com".to_string(),
                name: "example/tool".to_string(),
            }],
        };
        let image_b = Image {
            digest: "sha256:0123456789abcdef".to_string(),
            references: Vec::new(),
        };
        let provider = diverge_sdk::shared::Identity {
            issuer: "https://identity.diverge.network".to_string(),
            subject: "operator.provider".to_string(),
        };

        let tpl_a = build_tool_template(
            image_a,
            "work-google",
            "sha256:agentdigest",
            provider.clone(),
        );
        let tpl_b = build_tool_template(image_b, "work-google", "sha256:agentdigest", provider);

        let id_a = template_id(&tpl_a).expect("hash tpl_a");
        let id_b = template_id(&tpl_b).expect("hash tpl_b");
        assert_eq!(id_a, id_b);
        assert_eq!(id_a.len(), 64);

        let tool = Tool {
            template: id_a,
            owner: Owner::Template,
        };
        let serialized = serde_json::to_value(&tool).unwrap();
        assert_eq!(serialized["owner"], json!("template"));
    }
}
