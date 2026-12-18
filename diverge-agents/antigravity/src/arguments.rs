//! Arguments for `diverge-agent-antigravity`.

use diverge_sdk::shared::Identity;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::permission::{Grant, Reach, accounts, agents, tools};
use serde::{Deserialize, Serialize};

/// Which Antigravity account and agent identity this Diverge agent represents,
/// where its tool API is exposed, whom it may ask to sign in or approve actions,
/// and an optional custom `diverge-tool-antigravity` image override.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = example())]
pub struct Arguments {
    /// Label for the Google account shared across attached Antigravity agents.
    #[schemars(length(min = 1))]
    pub account_name: String,
    /// Name of this agent within the shared Antigravity tool (`diverge-<agent_name>`).
    #[schemars(length(min = 1))]
    pub agent_name: String,
    /// Provider identity exposing the Antigravity tool's `/api` at a public URL.
    pub provider: Identity,
    /// Whom the agent may ask (via Diverge requests) to sign in on the tool
    /// frontend or decide pending approvals.
    pub requests: Vec<Request>,
    /// Optional `diverge-tool-antigravity` image override (digest + references)
    /// for custom or local builds. Absent uses the image's compiled-in
    /// `TOOL_IMAGE_DIGEST` default, or is refused (`400`) if the image was built without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_image: Option<Image>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Accounts(Reach<accounts::Listed>),
    Agents(agents::Within),
    Tools(tools::Within),
}

impl From<Request> for Grant {
    fn from(request: Request) -> Self {
        match request {
            Request::Accounts(within) => Grant::Accounts(accounts::Permission::Over {
                actions: vec![accounts::Over::Request],
                within,
            }),
            Request::Agents(within) => Grant::Agents(agents::Permission::Over {
                actions: vec![agents::Over::Request],
                within,
            }),
            Request::Tools(within) => Grant::Tools(tools::Permission::Over {
                actions: vec![tools::Over::Request],
                within,
            }),
        }
    }
}

fn example() -> serde_json::Value {
    serde_json::json!({
        "account_name": "my-google-account",
        "agent_name": "antigravity-main",
        "provider": {
            "issuer": "https://identity.diverge.network",
            "subject": "operator.provider"
        },
        "requests": [
            { "accounts": "any" }
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_example_round_trips_and_grants_map() {
        let args: Arguments = serde_json::from_value(example()).expect("example arguments");
        assert_eq!(args.requests, vec![Request::Accounts(Reach::Any)]);
        let grants: Vec<Grant> = args.requests.into_iter().map(Grant::from).collect();
        assert_eq!(
            serde_json::to_value(grants).unwrap(),
            serde_json::json!([{ "accounts": { "actions": ["request"], "within": "any" } }])
        );
    }
}
