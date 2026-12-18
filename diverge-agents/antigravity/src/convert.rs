//! Mapping items streamed by `diverge-tool-antigravity` into Diverge chunks.

use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, AssistantTextContentChunk, AssistantToolCallChunk, NotificationChunk,
    ToolResponseChunk, UserTextContentChunk,
};
use rmcp::model::{CallToolResult, ContentBlock, TextContent};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::approvals::Approval;

const READ: &str = "resources/read";

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Item {
    Posted { key: String, text: String },
    Message { text: String },
    Typed { text: String },
    Activity(Value),
    Approval(Approval),
    Event { event: Value },
    Other(Value),
    ToolCall {
        call: String,
        name: String,
        arguments: Value,
    },
    ToolResult {
        call: String,
        is_error: bool,
        #[serde(default)]
        content: Value,
        #[serde(default)]
        structured_content: Option<Value>,
    },
    ToolRefused {
        call: String,
        name: String,
        #[serde(default)]
        arguments: Value,
        why: String,
    },
    ResourceRead {
        read: String,
        uri: String,
    },
    ResourceResult {
        read: String,
        is_error: bool,
        #[serde(default)]
        contents: Value,
    },
    Error(Value),
    Idle {},
}

#[derive(Debug, PartialEq)]
pub enum Converted {
    Chunks(Vec<AgenticLoopChunk>),
    Approval(Approval),
    Error(Value),
    Idle,
}

pub fn notification(message: Value, is_fatal: bool) -> AgenticLoopChunk {
    AgenticLoopChunk::Notification(NotificationChunk {
        r#type: Default::default(),
        is_fatal,
        message,
        meta: None,
    })
}

fn strip_meta_fields(kind: &str, mut value: Value) -> Value {
    if let Some(members) = value.as_object_mut() {
        members.remove("type");
        members.remove("at");
    }
    json!({ "kind": kind, "value": value })
}

fn user(key: Option<String>, text: String) -> AgenticLoopChunk {
    AgenticLoopChunk::UserTextContent(UserTextContentChunk {
        r#type: Default::default(),
        key,
        inner: TextContent::new(text),
    })
}

fn call(id: String, name: String, arguments: &Value) -> AgenticLoopChunk {
    AgenticLoopChunk::AssistantToolCall(AssistantToolCallChunk {
        r#type: Default::default(),
        parent_tool_call_id: None,
        id,
        meta: None,
        name,
        arguments: Some(arguments.to_string()),
    })
}

fn response(
    id: String,
    content: Value,
    structured: Option<Value>,
    is_error: bool,
) -> AgenticLoopChunk {
    let blocks = match content {
        Value::Null => Vec::new(),
        content => serde_json::from_value::<Vec<ContentBlock>>(content.clone())
            .unwrap_or_else(|_| vec![ContentBlock::text(content.to_string())]),
    };
    let mut inner = if is_error {
        CallToolResult::error(blocks)
    } else {
        CallToolResult::success(blocks)
    };
    inner.structured_content = structured;
    AgenticLoopChunk::ToolResponse(ToolResponseChunk {
        r#type: Default::default(),
        parent_tool_call_id: None,
        id,
        inner,
    })
}

pub fn convert(data: &str) -> Converted {
    let whole: Value =
        serde_json::from_str(data).unwrap_or_else(|_| Value::String(data.to_string()));
    let Ok(item) = serde_json::from_value::<Item>(whole.clone()) else {
        return Converted::Chunks(vec![notification(
            json!({ "kind": "unknown", "value": whole }),
            false,
        )]);
    };
    Converted::Chunks(match item {
        Item::Posted { key, text } => vec![user(Some(key), text)],
        Item::Message { text } => vec![AgenticLoopChunk::AssistantTextContent(
            AssistantTextContentChunk {
                r#type: Default::default(),
                parent_tool_call_id: None,
                logprobs: None,
                inner: TextContent::new(text),
            },
        )],
        Item::Typed { text } => vec![user(None, text)],
        Item::ToolCall {
            call: id,
            name,
            arguments,
        } => vec![call(id, name, &arguments)],
        Item::ToolResult {
            call: id,
            is_error,
            content,
            structured_content,
        } => vec![response(id, content, structured_content, is_error)],
        Item::ToolRefused {
            call: id,
            name,
            arguments,
            why,
        } => vec![
            call(id.clone(), name, &arguments),
            response(id, json!([{ "type": "text", "text": why }]), None, true),
        ],
        Item::ResourceRead { read, uri } => vec![call(read, READ.to_string(), &json!({ "uri": uri }))],
        Item::ResourceResult {
            read,
            is_error,
            contents,
        } => {
            let content = match contents {
                Value::Array(contents) => Value::Array(
                    contents
                        .into_iter()
                        .map(|resource| json!({ "type": "resource", "resource": resource }))
                        .collect(),
                ),
                Value::Null => Value::Null,
                Value::String(why) => json!([{ "type": "text", "text": why }]),
                other => json!([{ "type": "text", "text": other.to_string() }]),
            };
            vec![response(read, content, None, is_error)]
        }
        Item::Activity(value) => vec![notification(strip_meta_fields("activity", value), false)],
        Item::Event { event } => {
            vec![notification(json!({ "kind": "event", "value": event }), false)]
        }
        Item::Other(value) => vec![notification(strip_meta_fields("other", value), false)],
        Item::Approval(approval) => return Converted::Approval(approval),
        Item::Error(value) => return Converted::Error(strip_meta_fields("error", value)),
        Item::Idle {} => return Converted::Idle,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunks(item: Value) -> Vec<Value> {
        match convert(&item.to_string()) {
            Converted::Chunks(chunks) => chunks
                .iter()
                .map(|chunk| serde_json::to_value(chunk).unwrap())
                .collect(),
            other => panic!("not chunks: {other:?}"),
        }
    }

    #[test]
    fn maps_posted_typed_message_and_tools() {
        assert_eq!(
            chunks(json!({"type": "posted", "at": 1, "key": "k1", "text": "hello"})),
            [json!({"type": "user_text_content", "key": "k1", "text": "hello"})]
        );
        assert_eq!(
            chunks(json!({"type": "typed", "at": 1, "id": "u1", "text": "hi"})),
            [json!({"type": "user_text_content", "text": "hi"})]
        );
        assert_eq!(
            chunks(json!({"type": "message", "at": 1, "id": "a1", "text": "ok"})),
            [json!({"type": "assistant_text_content", "text": "ok"})]
        );
        assert_eq!(
            chunks(json!({"type": "tool_call", "at": 1, "call": "c1", "name": "t", "arguments": {"x": 1}})),
            [json!({"type": "assistant_tool_call", "id": "c1", "name": "t", "arguments": "{\"x\":1}"})]
        );
    }

    #[test]
    fn maps_approval_error_and_idle() {
        let Converted::Approval(ap) = convert(
            &json!({"type": "approval", "at": 1, "id": "ap1", "status": "pending", "summary": "Run shell"})
                .to_string(),
        ) else {
            panic!("expected approval");
        };
        assert_eq!(ap.id, "ap1");
        assert!(matches!(
            convert(&json!({"type": "error", "at": 1, "kind": "x", "message": "bad"}).to_string()),
            Converted::Error(_)
        ));
        assert_eq!(
            convert(&json!({"type": "idle", "at": 1}).to_string()),
            Converted::Idle
        );
    }
}
