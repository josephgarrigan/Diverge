//! Conversion from `agy` `stream-json` events into Diverge [`AgenticLoopChunk`]s.

use std::collections::BTreeMap;

use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, AssistantTextContentChunk, AssistantToolCallChunk, NotificationChunk,
    ToolResponseChunk,
};
use rmcp::model::{CallToolResult, ContentBlock, TextContent};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{ResultPayload, StepUpdate, StreamEvent, Usage};

/// Stateful converter for a single `agy` process run.
#[derive(Debug, Default)]
pub struct Converter {
    /// Open tool calls keyed by `step_index`, mapped to minted UUID v4 call IDs.
    open_calls: BTreeMap<u64, String>,
    /// Cumulative usage baseline across turns in `--input-format stream-json`.
    pub baseline: Usage,
}

impl Converter {
    /// Computes the per-turn delta against cumulative `baseline` and updates it.
    pub fn record_usage_delta(&mut self, cumulative: Usage) -> Usage {
        let delta = if cumulative.total_tokens < self.baseline.total_tokens {
            cumulative
        } else {
            Usage {
                input_tokens: cumulative.input_tokens.saturating_sub(self.baseline.input_tokens),
                output_tokens: cumulative.output_tokens.saturating_sub(self.baseline.output_tokens),
                thinking_tokens: cumulative
                    .thinking_tokens
                    .saturating_sub(self.baseline.thinking_tokens),
                cache_read_tokens: cumulative
                    .cache_read_tokens
                    .saturating_sub(self.baseline.cache_read_tokens),
                total_tokens: cumulative.total_tokens.saturating_sub(self.baseline.total_tokens),
            }
        };
        self.baseline = cumulative;
        delta
    }

    /// Converts one parsed [`StreamEvent`] into Diverge chunks appended to `chunks`.
    /// Note: non-`SUCCESS` [`ResultPayload`] errors are surfaced by the caller via
    /// the stream error relay (`FATALITY IS FINALITY`) as well as usage tracking.
    pub fn convert(&mut self, event: StreamEvent, chunks: &mut Vec<AgenticLoopChunk>) {
        match event {
            StreamEvent::Init { .. } => {}
            StreamEvent::StepUpdate { step_update } => self.convert_step(step_update, chunks),
            StreamEvent::Result { result } => self.convert_result(result),
        }
    }

    fn convert_step(&mut self, step: StepUpdate, chunks: &mut Vec<AgenticLoopChunk>) {
        if let Some(subagent) = step.subagent_info {
            chunks.push(notification(
                json!({ "kind": "subagent", "subagent_info": subagent }),
                false,
            ));
        }

        if let Some(delta) = step.text_delta
            && step.step_type == "agent_response"
            && !delta.is_empty()
        {
            chunks.push(AgenticLoopChunk::AssistantTextContent(
                AssistantTextContentChunk {
                    r#type: Default::default(),
                    parent_tool_call_id: None,
                    logprobs: None,
                    inner: TextContent::new(delta),
                },
            ));
            return;
        }

        if step.step_type == "tool" {
            let raw_name = step
                .tool_info
                .as_ref()
                .and_then(|info| info.name.as_deref())
                .or(step.tool_name.as_deref())
                .unwrap_or("tool");
            let name = normalize_tool_name(raw_name);
            let arguments = step
                .tool_info
                .as_ref()
                .and_then(|info| info.parameters.as_ref())
                .map(|v| v.to_string());

            let call_id = if let Some(existing) = self.open_calls.get(&step.step_index) {
                existing.clone()
            } else {
                let id = Uuid::new_v4().to_string();
                self.open_calls.insert(step.step_index, id.clone());
                chunks.push(AgenticLoopChunk::AssistantToolCall(
                    AssistantToolCallChunk {
                        r#type: Default::default(),
                        parent_tool_call_id: None,
                        id: id.clone(),
                        meta: None,
                        name,
                        arguments,
                    },
                ));
                id
            };

            if step.state == "DONE" {
                self.open_calls.remove(&step.step_index);
                let result = tool_result(step.tool_info.as_ref());
                chunks.push(AgenticLoopChunk::ToolResponse(ToolResponseChunk {
                    r#type: Default::default(),
                    parent_tool_call_id: None,
                    id: call_id,
                    inner: result,
                }));
            }
        }
    }

    fn convert_result(&mut self, result: ResultPayload) {
        if let Some(usage) = result.usage {
            let _ = self.record_usage_delta(usage);
        }
    }
}

/// Strips Diverge MCP server prefixes when the `diverge` server owns the tool.
fn normalize_tool_name(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix("mcp__diverge__") {
        rest.to_string()
    } else if let Some(rest) = raw.strip_prefix("diverge/") {
        rest.to_string()
    } else {
        raw.to_string()
    }
}

fn tool_result(info: Option<&super::ToolInfo>) -> CallToolResult {
    let Some(info) = info else {
        return CallToolResult::success(Vec::new());
    };
    if let Some(error) = &info.error {
        let message = error
            .message
            .clone()
            .or_else(|| error.kind.clone())
            .unwrap_or_else(|| "tool execution failed".to_string());
        return CallToolResult::error(vec![ContentBlock::text(message)]);
    }
    let text = match &info.output {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    if text.is_empty() {
        CallToolResult::success(Vec::new())
    } else {
        CallToolResult::success(vec![ContentBlock::text(text)])
    }
}

pub fn notification(message: Value, is_fatal: bool) -> AgenticLoopChunk {
    AgenticLoopChunk::Notification(NotificationChunk {
        r#type: Default::default(),
        is_fatal,
        message,
        meta: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_init_streaming_text_and_tool_lifecycle() {
        let lines = [
            r#"{"event":"init","conversation_id":"conv-1","init":{"cwd":"/work","tools":["run_command"],"permission_mode":"always-proceed"}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":1,"state":"ACTIVE","step_type":"agent_response","text_delta":"Hel"}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":1,"state":"DONE","step_type":"agent_response","text_delta":"lo!"}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":2,"state":"ACTIVE","step_type":"tool","tool_name":"diverge/search","tool_info":{"name":"diverge/search","parameters":{"q":"rust"}}}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":2,"state":"DONE","step_type":"tool","tool_name":"diverge/search","tool_info":{"name":"diverge/search","parameters":{"q":"rust"},"output":"found 3"}}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":3,"state":"DONE","step_type":"tool","tool_name":"run_command","tool_info":{"name":"run_command","parameters":{"CommandLine":"false"},"error":{"type":"exit","message":"failed"}}}}"#,
            r#"{"event":"result","result":{"conversation_id":"conv-1","status":"SUCCESS","response":"Hello!","num_turns":1,"usage":{"input_tokens":100,"output_tokens":20,"thinking_tokens":5,"cache_read_tokens":0,"total_tokens":120}}}"#,
        ];

        let mut converter = Converter::default();
        let mut chunks = Vec::new();
        for line in lines {
            let ev: StreamEvent = serde_json::from_str(line).expect("valid stream event");
            converter.convert(ev, &mut chunks);
        }

        assert_eq!(chunks.len(), 6);
        assert!(matches!(
            &chunks[0],
            AgenticLoopChunk::AssistantTextContent(c) if c.inner.text == "Hel"
        ));
        assert!(matches!(
            &chunks[1],
            AgenticLoopChunk::AssistantTextContent(c) if c.inner.text == "lo!"
        ));
        let call_id = match &chunks[2] {
            AgenticLoopChunk::AssistantToolCall(c) => {
                assert_eq!(c.name, "search");
                c.id.clone()
            }
            other => panic!("expected tool call, got {other:?}"),
        };
        match &chunks[3] {
            AgenticLoopChunk::ToolResponse(r) => {
                assert_eq!(r.id, call_id);
                assert_ne!(r.inner.is_error, Some(true));
            }
            other => panic!("expected tool response, got {other:?}"),
        }
        assert!(matches!(&chunks[4], AgenticLoopChunk::AssistantToolCall(c) if c.name == "run_command"));
        match &chunks[5] {
            AgenticLoopChunk::ToolResponse(r) => {
                assert_eq!(r.inner.is_error, Some(true));
            }
            other => panic!("expected error tool response, got {other:?}"),
        }
        assert_eq!(converter.baseline.total_tokens, 120);
    }

    #[test]
    fn cumulative_usage_computes_per_turn_delta() {
        let mut converter = Converter::default();
        let first = converter.record_usage_delta(Usage {
            input_tokens: 100,
            output_tokens: 10,
            thinking_tokens: 2,
            cache_read_tokens: 50,
            total_tokens: 110,
        });
        assert_eq!(first.total_tokens, 110);

        let second = converter.record_usage_delta(Usage {
            input_tokens: 140,
            output_tokens: 25,
            thinking_tokens: 5,
            cache_read_tokens: 120,
            total_tokens: 165,
        });
        assert_eq!(second.input_tokens, 40);
        assert_eq!(second.output_tokens, 15);
        assert_eq!(second.thinking_tokens, 3);
        assert_eq!(second.cache_read_tokens, 70);
        assert_eq!(second.total_tokens, 55);
    }
}
