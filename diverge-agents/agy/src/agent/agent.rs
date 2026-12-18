//! The `agy` agent definition.

use diverge_sdk::shared::containers::dependencies::Template;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Auth, Effort};

/// An agent running against Google Antigravity CLI (`agy`).
///
/// Antigravity CLI is a full agent harness with its own built-in tools,
/// subagents, and Streamable HTTP MCP client (`~/.gemini/config/mcp_config.json`).
/// [`dependencies`](Self::dependencies) lists the Diverge tool containers
/// deployed beside this agent and served through the proxy's MCP endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Agent {
    /// Antigravity model slug (e.g. `gemini-4-neon-high`, `gemini-4-carbon-high`,
    /// `gemini-4-hydrogen-high`), passed via `--model`. Absent uses the CLI default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Reasoning effort level passed via `--effort` (`low`, `medium`, `high`, `xhigh`, `max`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    /// Optional custom agent name passed via `--agent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Authentication method and credential (`google_oauth`, `gemini_api_key`, or `adc`).
    pub auth: Auth,
    /// Diverge tool container templates this agent depends on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<Template>,
}
