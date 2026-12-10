//! The MCP server: the tool's state, and the five tools served.

use std::sync::Arc;

use diverge_sdk::container_proxy::inside::Client;
use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};

use crate::caller;
use crate::store::Store;
use crate::tools;

/// What every MCP session shares: the proxy's client and the database
/// pool, made on first use.
#[derive(Default)]
pub struct State {
    /// The proxy, from the inside.
    pub client: Client,
    /// The corpus.
    pub store: Store,
}

/// The server one MCP session is served by: every session the proxy
/// opens is a clone of one corpus, so the state is the container's.
#[derive(Clone, Default)]
pub struct Corpus {
    state: Arc<State>,
}

impl Corpus {
    /// A corpus, holding nothing yet.
    pub fn new() -> Corpus {
        Corpus::default()
    }
}

/// The instructions an agent's MCP client is handed on connecting.
const INSTRUCTIONS: &str = "A corpus of one domain, kept as revisions and receipts. `admit` appends an entry's next \
revision; `get` and `revisions` read it back. `determine` appends what may happen to a subject, and `determination` \
reads every answer with the name of whoever gave it. `stories` is the queue, `transition` moves a story by an action \
its state allows, and `claim` takes a ready one — one claimant, under a lease. Nothing is ever edited or removed: an \
answer changes by a later receipt.";

impl ServerHandler for Corpus {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("corpus", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }

    async fn list_tools(&self, _request: Option<PaginatedRequestParams>, _context: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(tools::all()))
    }

    /// Every call: the tool by name, and the caller as the daemon
    /// attested it. A tool's own failure is its error result, for the
    /// agent to read; a request the daemon attested no caller for is
    /// refused, so no receipt carries a name the request chose.
    async fn call_tool(&self, request: CallToolRequestParams, context: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        if !tools::NAMES.contains(&request.name.as_ref()) {
            return Err(ErrorData::invalid_params(format!("the corpus has no tool named {}", request.name), None));
        }
        let who = match caller::who(&context.meta) {
            Ok(who) => who,
            Err(failure) => return Ok(CallToolResponse::from(CallToolResult::error(vec![rmcp::model::ContentBlock::text(failure.to_string())]))),
        };
        let outcome = tools::call(&request.name, &self.state, request.arguments.unwrap_or_default(), &who).await;
        Ok(CallToolResponse::from(match outcome {
            Ok(value) => CallToolResult::structured(value),
            Err(failure) => CallToolResult::error(vec![rmcp::model::ContentBlock::text(failure.to_string())]),
        }))
    }
}
