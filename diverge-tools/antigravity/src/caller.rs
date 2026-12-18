//! Daemon-attested caller extraction for `/api/*`.

use axum::http::HeaderMap;
use diverge_sdk::shared::mcp::attestation::Caller;

pub const BY_HAND: &str = "ANTIGRAVITY_TOOL_UNSTAMPED";

pub fn by_hand() -> bool {
    std::env::var(BY_HAND).is_ok_and(|value| value == "1")
}

pub fn caller(headers: &HeaderMap) -> Result<Caller, String> {
    let stamp = headers
        .get(diverge_sdk::shared::mcp::KEY)
        .ok_or_else(|| "the request carries no stamp".to_string())?;
    let text = stamp.to_str().map_err(|error| error.to_string())?;
    serde_json::from_str::<Caller>(text).map_err(|error| error.to_string())
}
