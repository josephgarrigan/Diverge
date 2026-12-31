//! Which protocol version a tool's server is spoken to on.
//!
//! A server that speaks both 2026-07-28 and an older version may deliver
//! its notifications on only one of them: on 2025-11-25 its session
//! stream carries whatever it sends; on 2026-07-28 only a
//! `subscriptions/listen` stream does, and only if the server took the
//! trouble to accept one. Its advertised capabilities are the same on
//! both. The rules:
//!
//! 1. **The newest first.** A session is dialled on 2026-07-28. A server
//!    that answers no `server/discover`, or supports no 2026-07-28, is
//!    spoken to on 2025-11-25 (rule 4).
//! 2. **Listened to where it promises notifications.** A server that
//!    advertises no list changes ([`advertised`]) stays on 2026-07-28:
//!    there is nothing to hear on either version. One that advertises
//!    some is asked for exactly those on a listen stream; acknowledged,
//!    it stays.
//! 3. **A listen refused** is a server without the hooks. Its legacy
//!    session stream is probed ([`legacy_stream`]): open, the session
//!    is dialled again on 2025-11-25, where its notifications travel;
//!    not open (a stateless server, or none older than 2026-07-28), it
//!    stays on 2026-07-28 without notifications.
//! 4. **2025-11-25** is the `initialize` handshake the client's own
//!    [`get_info`](rmcp::Service::get_info) asks for; a server that
//!    answers an older version is spoken to on that.
//! 5. **A caller's session is attested whole.** Every request and
//!    notification sent on it, on either version, carries the caller:
//!    see [`Attesting`]. The probe of a legacy stream states the
//!    caller on its `initialize`, as the session's own does.

use std::time::Duration;

use diverge_sdk::shared::mcp::{KEY, attest_request};
use diverge_sdk::shared::mcp::attestation::Caller;
use rmcp::model::{ClientConfig, ErrorCode, ProtocolVersion, ServerCapabilities, SubscriptionFilter};
use rmcp::service::{RunningService, Subscription};
use diverge_sdk::container_proxy::inside::transport;
use rmcp::transport::StreamableHttpClientTransport;

use tokio::sync::watch;

use super::Attesting;
use rmcp::{ClientLifecycleMode, RoleClient, Service, ServiceError, ServiceExt as _, serve_client_with_lifecycle};

/// The legacy version a session falls back to: rule 4.
pub const LEGACY: ProtocolVersion = ProtocolVersion::V_2025_11_25;

/// How long each request of the legacy stream's probe may take.
const PROBE: Duration = Duration::from_secs(10);

/// A dialled session, and its listen stream where it has one (rule 2).
pub struct Dialled<S: Service<RoleClient>> {
    pub client: RunningService<RoleClient, S>,
    pub listening: Option<(Subscription, SubscriptionFilter)>,
}

/// The list changes `capabilities` promise, as the listen stream that
/// asks for them; none where they promise none (rule 2).
pub fn advertised(capabilities: &ServerCapabilities) -> Option<SubscriptionFilter> {
    let tools = capabilities.tools.as_ref().and_then(|tools| tools.list_changed) == Some(true);
    let resources = capabilities.resources.as_ref().and_then(|resources| resources.list_changed) == Some(true);
    let prompts = capabilities.prompts.as_ref().and_then(|prompts| prompts.list_changed) == Some(true);
    if !(tools || resources || prompts) {
        return None;
    }
    let mut filter = SubscriptionFilter::builder();
    if tools {
        filter = filter.tools_list_changed();
    }
    if resources {
        filter = filter.resources_list_changed();
    }
    if prompts {
        filter = filter.prompts_list_changed();
    }
    Some(filter.build())
}

/// Dial the server at `url` with `service`, by rules 1 to 4. `caller`
/// is who the legacy probe introduces, as the session's own
/// `initialize` would. The error is the last dial's, in words.
pub async fn dial<S: Service<RoleClient> + Clone>(url: &str, service: S, caller: Option<&watch::Receiver<Caller>>) -> Result<Dialled<S>, String> {
    let modern = match caller {
        // Rule 5.
        Some(caller) => {
            serve_client_with_lifecycle(
                service.clone(),
                Attesting::new(StreamableHttpClientTransport::from_config(transport(url.to_string())), caller),
                ClientLifecycleMode::Discover { preferred_versions: vec![ProtocolVersion::V_2026_07_28] },
            )
            .await
        }
        None => {
            serve_client_with_lifecycle(
                service.clone(),
                StreamableHttpClientTransport::from_config(transport(url.to_string())),
                ClientLifecycleMode::Discover { preferred_versions: vec![ProtocolVersion::V_2026_07_28] },
            )
            .await
        }
    };
    let Ok(client) = modern else {
        // Rule 1: no 2026-07-28 here.
        return legacy(url, service, caller).await;
    };
    let Some(filter) = client.peer_info().and_then(|info| advertised(&info.capabilities)) else {
        return Ok(Dialled { client, listening: None });
    };
    match client.listen(filter.clone()).await {
        Ok(subscription) => Ok(Dialled { client, listening: Some((subscription, filter)) }),
        Err(ServiceError::McpError(error)) if error.code == ErrorCode::METHOD_NOT_FOUND => {
            // Rule 3.
            if legacy_stream(url, caller).await {
                client.cancellation_token().cancel();
                legacy(url, service, caller).await
            } else {
                Ok(Dialled { client, listening: None })
            }
        }
        Err(_) => Ok(Dialled { client, listening: None }),
    }
}

/// The `initialize` handshake, on the version `service` asks for: rule
/// 4. Everything sent on it attested where it is a caller's: rule 5.
async fn legacy<S: Service<RoleClient>>(url: &str, service: S, caller: Option<&watch::Receiver<Caller>>) -> Result<Dialled<S>, String> {
    let transport = StreamableHttpClientTransport::from_config(transport(url.to_string()));
    let client = match caller {
        Some(caller) => service.serve(Attesting::new(transport, caller)).await,
        None => service.serve(transport).await,
    }
    .map_err(|error| error.to_string())?;
    Ok(Dialled { client, listening: None })
}

/// Whether the server at `url` opens a legacy session's standing stream:
/// a session is made, its stream asked for, and the session ended
/// (rule 3). rmcp says nothing of this stream to its caller, so it is
/// asked here by hand.
async fn legacy_stream(url: &str, caller: Option<&watch::Receiver<Caller>>) -> bool {
    let http = reqwest::Client::new();
    let caller = caller.map(|caller| caller.borrow().clone());
    let caller = caller.as_ref();
    let mut params = ClientConfig::default().with_protocol_version(LEGACY);
    if let Some(caller) = caller {
        attest_request(&mut params, caller);
    }
    let initialize = serde_json::json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": params });
    let accept = "application/json, text/event-stream";
    let Ok(answer) = http.post(url).header("accept", accept).json(&initialize).timeout(PROBE).send().await else {
        return false;
    };
    let Some(session) = answer.headers().get("mcp-session-id").and_then(|value| value.to_str().ok()).map(str::to_string) else {
        return false;
    };
    drop(answer);
    let version = LEGACY.to_string();
    let initialized = match caller {
        Some(caller) => serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized", "params": { "_meta": { KEY: caller } } }),
        None => serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    };
    let _ = http.post(url).header("accept", accept).header("mcp-session-id", &session).header("mcp-protocol-version", &version).json(&initialized).timeout(PROBE).send().await;
    let open = http
        .get(url)
        .header("accept", "text/event-stream")
        .header("mcp-session-id", &session)
        .header("mcp-protocol-version", &version)
        .timeout(PROBE)
        .send()
        .await
        .is_ok_and(|answer| answer.status().is_success());
    let _ = http.delete(url).header("mcp-session-id", &session).header("mcp-protocol-version", &version).timeout(PROBE).send().await;
    open
}

#[cfg(test)]
mod tests {
    use rmcp::model::ServerCapabilities;

    use super::*;

    #[test]
    fn only_what_is_advertised_is_listened_for() {
        assert!(advertised(&ServerCapabilities::builder().enable_tools().build()).is_none());
        let filter = advertised(&ServerCapabilities::builder().enable_tools().enable_tool_list_changed().enable_resources().build()).expect("tools");
        assert_eq!((filter.tools_list_changed, filter.resources_list_changed, filter.prompts_list_changed), (Some(true), None, None));
        let filter = advertised(&ServerCapabilities::builder().enable_resources().enable_resources_list_changed().build()).expect("resources");
        assert_eq!((filter.tools_list_changed, filter.resources_list_changed), (None, Some(true)));
    }
}
