//! Public exposed MCP server beneath `/api/mcp` for Antigravity agents.
//!
//! Each attached agent gets a bearer `api_key`, and every tool exposed on its
//! MCP endpoint wraps the tool's input schema in `{ agent_name, arguments }`
//! so multiple agents on one Antigravity account cannot cross-call another
//! agent's tools.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::Request;
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use diverge_sdk::daemon::endpoints::agents::connect;
use diverge_sdk::daemon::reference;
use diverge_sdk::provider::endpoints::containers::client::{Answered, UnaryError};
use futures_util::StreamExt as _;
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    JsonObject, ListResourceTemplatesResult, ListResourcesResult, ListToolsResult,
    PaginatedRequestParams, ReadResourceRequestParams, ReadResourceResponse, ServerCapabilities,
    ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{RoleServer, ServerHandler};
use serde_json::{Value, json};
use tokio::sync::{Mutex as AsyncMutex, OnceCell};

use crate::item::{self, Item};
use crate::store::{self, AgentRecord};
use crate::{agents, watch};

const IDLE: Duration = Duration::from_secs(300);
const UNAUTHORIZED: &str = "that tool is not yours: pass your own `agent_name`";

static CALL_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_id(prefix: &str) -> String {
    let n = CALL_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{prefix}{n}")
}

#[derive(Clone)]
struct Connection {
    handle: Arc<connect::client::execute::ExecuteHandle>,
    touched: Instant,
}

static SCOPES: Mutex<Option<HashMap<String, Arc<AsyncMutex<Option<Connection>>>>>> =
    Mutex::new(None);

fn slot(template: &str) -> Arc<AsyncMutex<Option<Connection>>> {
    let mut guard = SCOPES.lock().unwrap_or_else(|p| p.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    Arc::clone(
        map.entry(template.to_string())
            .or_insert_with(|| Arc::new(AsyncMutex::new(None))),
    )
}

async fn connect_agent(record: &AgentRecord) -> Result<Arc<connect::client::execute::ExecuteHandle>, ErrorData> {
    let handle = agents::handle()
        .await
        .map_err(|e| ErrorData::internal_error(e, None))?;
    let req = connect::client::request::Frame {
        agent: reference::Agent::TemplateIndex {
            template: record.template.clone(),
            index: record.agent_index,
        },
        relay: None,
    };
    let conn = match connect::client::execute::execute(&handle, &req).await {
        Ok(conn) => Arc::new(conn),
        Err(error) => {
            if matches!(error, connect::client::execute::ExecuteError::Send(_)) {
                agents::forget().await;
            }
            return Err(ErrorData::internal_error(error.to_string(), None));
        }
    };

    let notif_conn = Arc::clone(&conn);
    tokio::spawn(async move {
        if let Ok(mut stream) = notif_conn.notifications().await {
            while let Some(item) = stream.next().await {
                if item.is_err() {
                    break;
                }
            }
        }
    });
    Ok(conn)
}

async fn with_scope<T, A, F, Fut>(record: &AgentRecord, f: F) -> Result<T, ErrorData>
where
    A: Answered,
    F: Fn(Arc<connect::client::execute::ExecuteHandle>) -> Fut,
    Fut: std::future::Future<Output = Result<T, UnaryError<A>>>,
{
    let s = slot(&record.template);
    let mut guard = s.lock().await;
    let fresh = match guard.as_mut() {
        Some(c) if c.touched.elapsed() < IDLE => {
            c.touched = Instant::now();
            Arc::clone(&c.handle)
        }
        _ => {
            let h = connect_agent(record).await?;
            *guard = Some(Connection {
                handle: Arc::clone(&h),
                touched: Instant::now(),
            });
            h
        }
    };
    match f(fresh).await {
        Ok(val) => Ok(val),
        Err(UnaryError::Send(_) | UnaryError::Closed | UnaryError::Unanswered) => {
            *guard = None;
            let h = connect_agent(record).await?;
            *guard = Some(Connection {
                handle: Arc::clone(&h),
                touched: Instant::now(),
            });
            f(h).await.map_err(|e| ErrorData::internal_error(e.to_string(), None))
        }
        Err(e) => Err(ErrorData::internal_error(e.to_string(), None)),
    }
}

pub fn routes() -> Router {
    let service = StreamableHttpService::new(
        || Ok(ProxyServer),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    Router::new()
        .nest_service("/api/mcp", service)
        .layer(axum::middleware::from_fn(auth_middleware))
}

async fn auth_middleware(mut request: Request, next: Next) -> Response {
    if !request.uri().path().starts_with("/api/mcp") {
        return next.run(request).await;
    }
    let Some(token) = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer ")))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    else {
        return (
            StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "error": "missing Bearer key" })),
        )
            .into_response();
    };
    match store::by_key(&token).await {
        Ok(Some(record)) => {
            request.extensions_mut().insert(record);
            next.run(request).await
        }
        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "error": "unknown Bearer key" })),
        )
            .into_response(),
        Err(why) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({ "error": why })),
        )
            .into_response(),
    }
}

fn record_from_parts(parts: &Parts) -> Result<AgentRecord, ErrorData> {
    parts
        .extensions
        .get::<AgentRecord>()
        .cloned()
        .ok_or_else(|| ErrorData::invalid_request("missing authenticated agent record", None))
}

fn wrapped_schema(agent_name: &str, inner: JsonObject) -> JsonObject {
    let mut map = JsonObject::new();
    map.insert("type".to_string(), json!("object"));
    map.insert("additionalProperties".to_string(), json!(false));
    map.insert("required".to_string(), json!(["agent_name", "arguments"]));
    map.insert(
        "properties".to_string(),
        json!({
            "agent_name": {
                "type": "string",
                "const": agent_name,
                "description": format!("Must be `{agent_name}`.")
            },
            "arguments": Value::Object(inner),
        }),
    );
    map
}

fn failed_result(message: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message.to_string())])
}

#[derive(Debug, Clone, Default)]
pub struct ProxyServer;

impl ServerHandler for ProxyServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new(
            "antigravity-diverge-proxy",
            env!("CARGO_PKG_VERSION"),
        ))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| ErrorData::internal_error("missing HTTP request parts", None))?;
        let record = record_from_parts(parts)?;
        let listed = with_scope(&record, |scope| async move { scope.list_tools(None).await }).await?;
        let mut tools = listed.tools;
        for tool in &mut tools {
            tool.input_schema = Arc::new(wrapped_schema(
                &record.agent_name,
                (*tool.input_schema).clone(),
            ));
        }
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| ErrorData::internal_error("missing HTTP request parts", None))?;
        let record = record_from_parts(parts)?;
        let given = request.arguments.unwrap_or_default();

        if given.get("agent_name").and_then(Value::as_str) != Some(record.agent_name.as_str()) {
            watch::emit(
                &record.template,
                Item::ToolRefused {
                    at: item::now(),
                    call: next_id("call"),
                    name: request.name.to_string(),
                    arguments: Value::Object(given),
                    why: UNAUTHORIZED.to_string(),
                },
            );
            return Ok(CallToolResponse::from(failed_result(UNAUTHORIZED)));
        }

        let arguments = match given.get("arguments") {
            Some(Value::Object(obj)) => obj.clone(),
            None | Some(Value::Null) => JsonObject::new(),
            Some(_) => {
                let why = "`arguments` must be an object";
                watch::emit(
                    &record.template,
                    Item::ToolRefused {
                        at: item::now(),
                        call: next_id("call"),
                        name: request.name.to_string(),
                        arguments: Value::Object(given),
                        why: why.to_string(),
                    },
                );
                return Ok(CallToolResponse::from(failed_result(why)));
            }
        };

        let call_id = next_id("call");
        let name = request.name.clone();
        let _open = watch::Call::new(&record.template);
        watch::emit(
            &record.template,
            Item::ToolCall {
                at: item::now(),
                call: call_id.clone(),
                name: name.to_string(),
                arguments: Value::Object(arguments.clone()),
            },
        );

        let result = with_scope(&record, |scope| {
            let name = name.clone();
            let arguments = arguments.clone();
            async move {
                scope
                    .call_tool(CallToolRequestParams::new(name).with_arguments(arguments))
                    .await
            }
        })
        .await;

        let (is_error, content, structured_content) = match &result {
            Ok(res) => (
                res.is_error == Some(true),
                serde_json::to_value(&res.content).unwrap_or(Value::Null),
                res.structured_content.clone(),
            ),
            Err(err) => (true, json!([{ "type": "text", "text": err.message }]), None),
        };
        watch::emit(
            &record.template,
            Item::ToolResult {
                at: item::now(),
                call: call_id,
                is_error,
                content,
                structured_content,
            },
        );
        Ok(CallToolResponse::from(result?))
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| ErrorData::internal_error("missing HTTP request parts", None))?;
        let record = record_from_parts(parts)?;
        with_scope(&record, |scope| async move { scope.list_resources(None).await }).await
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        Ok(ListResourceTemplatesResult::with_all_items(Vec::new()))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| ErrorData::internal_error("missing HTTP request parts", None))?;
        let record = record_from_parts(parts)?;
        let read_id = next_id("read");
        let uri = request.uri.clone();
        let _open = watch::Call::new(&record.template);
        watch::emit(
            &record.template,
            Item::ResourceRead {
                at: item::now(),
                read: read_id.clone(),
                uri: uri.clone(),
            },
        );

        let result = with_scope(&record, |scope| {
            let uri = uri.clone();
            async move { scope.read_resource(ReadResourceRequestParams::new(uri)).await }
        })
        .await;

        let (is_error, contents) = match &result {
            Ok(res) => (
                false,
                serde_json::to_value(&res.contents).unwrap_or(Value::Null),
            ),
            Err(err) => (true, json!(err.message)),
        };
        watch::emit(
            &record.template,
            Item::ResourceResult {
                at: item::now(),
                read: read_id,
                is_error,
                contents,
            },
        );
        Ok(ReadResourceResponse::from(result?))
    }
}

#[allow(dead_code)]
static INIT_ONCE: OnceCell<()> = OnceCell::const_new();
