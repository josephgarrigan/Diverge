//! Internal Diverge MCP server at `/mcp` for inspecting/linking the
//! Antigravity conversation ID owned by the calling agent.

use std::sync::Arc;

use diverge_sdk::daemon::key;
use diverge_sdk::shared::mcp::attestation::{self, Caller};
use rmcp::ErrorData;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    JsonObject, ListToolsResult, MetaObject, PaginatedRequestParams, ServerCapabilities,
    ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::store;

const SET: &str = "set_conversation";
const GET: &str = "get_conversation";
const CLEAR: &str = "clear_conversation";

const INSTRUCTIONS: &str = "Manage the Antigravity conversation ID linked to this Diverge agent.";

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetParams {
    pub conversation_id: String,
    #[serde(default)]
    pub workspace_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Nothing {}

fn tool<P: JsonSchema>(name: &'static str, description: &'static str) -> Tool {
    let schema = serde_json::to_value(schemars::schema_for!(P))
        .ok()
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    Tool::new(name, description, Arc::new(schema))
}

fn caller_agent(meta: &MetaObject) -> Result<key::Agent, String> {
    match attestation::request(meta) {
        Ok(Caller::Agent(agent)) => Ok(agent.key),
        Ok(Caller::Client { .. }) => Err("call this as the agent, not a client".to_string()),
        Ok(Caller::Tool { .. }) => Err("call this as the agent, not a tool".to_string()),
        Ok(Caller::Public { .. }) => Err("call this as the agent, not the public".to_string()),
        Err(error) => Err(error.to_string()),
    }
}

async fn dispatch(name: &str, agent: &key::Agent, args: JsonObject) -> Result<Value, String> {
    match name {
        SET => {
            let SetParams {
                conversation_id,
                workspace_path,
            } = serde_json::from_value(Value::Object(args))
                .map_err(|e| format!("invalid parameters: {e}"))?;
            if conversation_id.trim().is_empty() {
                return Err("`conversation_id` cannot be empty".to_string());
            }
            if !store::set_conversation(&agent.template, &conversation_id, workspace_path.as_deref())
                .await?
            {
                return Err("this agent template is not synced in the Antigravity tool yet".to_string());
            }
            Ok(json!({ "set": true, "conversation_id": conversation_id }))
        }
        GET => {
            let Nothing {} = serde_json::from_value(Value::Object(args))
                .map_err(|e| format!("invalid parameters: {e}"))?;
            let record = store::by_template(&agent.template)
                .await?
                .ok_or_else(|| "this agent template is not synced yet".to_string())?;
            Ok(match record.conversation_id {
                Some(id) => json!({ "set": true, "conversation_id": id }),
                None => json!({ "set": false }),
            })
        }
        CLEAR => {
            let Nothing {} = serde_json::from_value(Value::Object(args))
                .map_err(|e| format!("invalid parameters: {e}"))?;
            Ok(json!({ "cleared": store::clear_conversation(&agent.template).await? }))
        }
        _ => Err(format!("unknown tool {name}")),
    }
}

#[derive(Debug, Clone, Default)]
pub struct Server;

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "antigravity-tool",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(vec![
            tool::<SetParams>(
                SET,
                "Bind an Antigravity conversation ID (and optional workspace path) to this agent.",
            ),
            tool::<Nothing>(GET, "Get the Antigravity conversation ID bound to this agent."),
            tool::<Nothing>(CLEAR, "Clear the Antigravity conversation ID bound to this agent."),
        ]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if ![SET, GET, CLEAR].contains(&request.name.as_ref()) {
            return Err(ErrorData::invalid_params(
                format!("unknown tool {}", request.name),
                None,
            ));
        }
        let attested = |meta: &MetaObject| meta.0.contains_key(diverge_sdk::shared::mcp::KEY);
        let meta = match request.meta.as_ref() {
            Some(m) if !attested(&context.meta.0) && attested(&m.0) => &m.0,
            _ => &context.meta.0,
        };
        let outcome = async {
            let agent = caller_agent(meta)?;
            dispatch(&request.name, &agent, request.arguments.unwrap_or_default()).await
        }
        .await;
        Ok(CallToolResponse::from(match outcome {
            Ok(value) => CallToolResult::structured(value),
            Err(why) => CallToolResult::error(vec![ContentBlock::text(why)]),
        }))
    }
}
