//! The client: the proxy, from the inside.

use rmcp::model::{ClientCapabilities, ClientConfig, Implementation};
use rmcp::service::RunningService;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::{RoleClient, ServiceExt as _};
use tokio::sync::OnceCell;

use super::Error;

/// The proxy beside the container, as one client.
///
/// Made without a connection and held for the program's life; every
/// feature the proxy carries is a method here, each feature in its own
/// file — the MCP exchanges in `mcp.rs`, the civilization in `civilization.rs`,
/// Postgres in `postgres.rs`. MCP opens its session the first time it
/// is used; the civilization is
/// a WebSocket the program dials when it asks, and holds as a handle;
/// Postgres is the program's own driver dialing the URL the client
/// names. There is nothing to connect and nothing to close: a session
/// ends when the client is dropped.
#[derive(Default)]
pub struct Client {
    /// The MCP session with the proxy's server at `/mcp`, made
    /// by the first MCP method that needs it.
    mcp: OnceCell<RunningService<RoleClient, ClientConfig>>,
}

impl Client {
    /// The client. No I/O happens here.
    pub fn new() -> Self {
        Self::default()
    }

    /// The MCP session, dialed and initialized on first use.
    ///
    /// Concurrent first callers wait for the one dial; a dial that
    /// failed leaves nothing behind, so the next call tries again.
    /// The session's handler is fixed: it answers the server's
    /// requests with refusals and ignores its notifications, exactly
    /// as rmcp's default does, and announces this crate as the
    /// client rather than rmcp.
    pub(crate) async fn mcp(
        &self,
    ) -> Result<&RunningService<RoleClient, ClientConfig>, Error> {
        self.mcp
            .get_or_try_init(|| async {
                ClientConfig::new(
                    ClientCapabilities::default(),
                    Implementation::new("diverge", env!("CARGO_PKG_VERSION")),
                )
                .serve(StreamableHttpClientTransport::with_client(
                    // rmcp's own default beside the loopback: no idle
                    // connection kept. The proxy redirects nothing.
                    loopback().pool_max_idle_per_host(0).redirect(reqwest::redirect::Policy::none()).build().expect("a client of the loopback is built"),
                    transport(crate::container_proxy::inside::mcp_url()),
                ))
                .await
                .map_err(Error::McpConnect)
            })
            .await
    }
}

/// The MCP transport to `uri` on the container's loopback, with none of
/// rmcp's own bounds:
///
/// - An answer of any size is read. What is over
///   [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE) is refused where the
///   protocol says so, as the error of that one exchange; rmcp's bound,
///   16 MiB, is under it, and ends the whole session.
/// - Any number of requests wait for their answers at once. rmcp sends
///   16 at a time to a server that answers in plain JSON, and holds the
///   rest back until one is answered.
pub fn transport(uri: String) -> StreamableHttpClientTransportConfig {
    let mut config = StreamableHttpClientTransportConfig::with_uri(uri);
    config.max_sse_event_size = usize::MAX;
    config.max_json_response_size = usize::MAX;
    config.max_concurrent_requests = usize::MAX;
    config
}

/// A client of the container's loopback: plain HTTP to the proxy
/// beside the program, which speaks no TLS. Where this crate is built
/// with TLS — the `tls` feature, for its other clients — no root
/// certificate is loaded, from the system or built in: an image need
/// carry no certificate store for its program to reach the proxy, and
/// a client that read the system's would not be built in one that
/// has none. Nothing is read in building it, so it is built.
pub(crate) fn loopback() -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder();
    #[cfg(feature = "tls")]
    let builder = builder.tls_certs_only(std::iter::empty());
    builder
}
