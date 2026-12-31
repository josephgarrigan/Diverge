//! The name the tool's server gives itself, asked once at the begin.

use diverge_sdk::shared::error::Error;
use diverge_sdk::shared::mcp::prefix::fold;
use rmcp::model::{ClientConfig, ClientResult, ServerNotification, ServerRequest};
use rmcp::service::{NotificationContext, RequestContext, ServiceExt as _};
use rmcp::model::ProtocolVersion;
use diverge_sdk::container_proxy::inside::transport;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::{ClientLifecycleMode, serve_client_with_lifecycle};
use rmcp::{ErrorData, RoleClient, Service};

use super::{url, version};
use crate::program::Failed;

/// The server's `serverInfo.name`, as it answers a `server/discover` on
/// 2026-07-28, or else one `initialize`.
///
/// The rules:
///
/// 1. **One session, of no caller.** It is dialled, initialized with
///    nothing under `_meta` — no caller is asking — and closed as soon
///    as the answer is read. No exchange is put on it, and it is no
///    caller's session: every caller's own is dialled on its first
///    exchange, as before.
/// 2. **The server answers by now.** The program answered its
///    registration, so its server is up: a dial or an `initialize`
///    that fails is the begin's refusal, in the failure's own words,
///    and nothing is retried.
/// 3. **The name is required.** An answer that carries no
///    `serverInfo`, or a name [`fold`] leaves nothing of, is the
///    refusal: the tool's list is merged under its name, and there is
///    nothing else to merge it under.
/// 4. **It is told as the server said it.** Unfolded: whoever merges
///    the list folds it.
pub async fn name() -> Result<String, Failed> {
    let modern = serve_client_with_lifecycle(
        Asker,
        StreamableHttpClientTransport::from_config(transport(url())),
        ClientLifecycleMode::Discover { preferred_versions: vec![ProtocolVersion::V_2026_07_28] },
    )
    .await
    .ok()
    .and_then(|client| {
        let name = client.peer_info().and_then(|info| info.server_info.as_ref().map(|server| server.name.clone()));
        client.cancellation_token().cancel();
        name
    });
    let name = match modern {
        Some(name) => Some(name),
        None => {
            let client = Asker
                .serve(StreamableHttpClientTransport::from_config(transport(url())))
                .await
                .map_err(|error| refusal(format!("the server did not answer `initialize`: {error}")))?;
            let name = client
                .peer_info()
                .and_then(|info| info.server_info.as_ref().map(|server| server.name.clone()));
            client.cancellation_token().cancel();
            name
        }
    };
    let name = name.ok_or_else(|| refusal("the server's `initialize` answer carries no `serverInfo`".to_string()))?;
    if fold(&name).is_none() {
        return Err(refusal(format!(
            "the server names itself `{name}`, which holds no letter or digit to name its tools by"
        )));
    }
    Ok(name)
}

/// Why the name could not be had, as the begin's `Error`.
fn refusal(reason: String) -> Failed {
    Failed::Error(Error(serde_json::json!({
        "kind": "program",
        "error": reason,
    })))
}

/// The asker's own side: it introduces nobody, answers the server's
/// ping and nothing else, and hears no notification.
struct Asker;

impl Service<RoleClient> for Asker {
    async fn handle_request(
        &self,
        request: ServerRequest,
        _context: RequestContext<RoleClient>,
    ) -> Result<ClientResult, ErrorData> {
        match request {
            ServerRequest::PingRequest(_) => Ok(ClientResult::empty(())),
            _ => Err(ErrorData::internal_error(
                "the proxy answers no server request but ping",
                None,
            )),
        }
    }

    async fn handle_notification(
        &self,
        _notification: ServerNotification,
        _context: NotificationContext<RoleClient>,
    ) -> Result<(), ErrorData> {
        Ok(())
    }

    /// The `initialize` it opens with: nothing under `_meta`.
    fn get_info(&self) -> ClientConfig {
        ClientConfig::default().with_protocol_version(version::LEGACY)
    }
}
