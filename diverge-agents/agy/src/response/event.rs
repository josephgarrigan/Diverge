//! Typed events emitted by `agy --output-format stream-json`.

use serde::Deserialize;
use serde_json::Value;

/// One NDJSON line emitted by `agy --output-format stream-json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum StreamEvent {
    Init {
        #[serde(default)]
        conversation_id: String,
        init: InitPayload,
    },
    StepUpdate {
        step_update: StepUpdate,
    },
    Result {
        result: ResultPayload,
    },
}

/// Payload for the initial `init` event.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct InitPayload {
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub permission_mode: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub json_schema: Option<Value>,
}

/// Payload for a `step_update` event.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StepUpdate {
    #[serde(default)]
    pub conversation_id: String,
    pub step_index: u64,
    pub state: String,
    pub step_type: String,
    #[serde(default)]
    pub tool_name: Option<String>,
    #[serde(default)]
    pub text_delta: Option<String>,
    #[serde(default)]
    pub duration_seconds: Option<f64>,
    #[serde(default)]
    pub usage: Option<Usage>,
    #[serde(default)]
    pub tool_info: Option<ToolInfo>,
    #[serde(default)]
    pub subagent_info: Option<Value>,
}

/// Tool call details carried on `step_type == "tool"`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ToolInfo {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub parameters: Option<Value>,
    #[serde(default)]
    pub output: Option<Value>,
    #[serde(default)]
    pub error: Option<ToolError>,
}

/// Error payload inside `tool_info`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ToolError {
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

/// Terminal payload for a `result` event.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResultPayload {
    #[serde(default)]
    pub conversation_id: String,
    pub status: String,
    #[serde(default)]
    pub response: String,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub duration_seconds: Option<f64>,
    #[serde(default)]
    pub num_turns: u64,
    #[serde(default)]
    pub usage: Option<Usage>,
}

/// Cumulative token usage reported by `agy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub thinking_tokens: u64,
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub total_tokens: u64,
}
