//! Events streamed from `diverge-tool-antigravity` to `diverge-agent-antigravity`.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Item {
    Posted {
        at: u64,
        key: String,
        text: String,
    },
    Message {
        at: u64,
        id: String,
        text: String,
    },
    Typed {
        at: u64,
        id: String,
        text: String,
    },
    Activity {
        at: u64,
        kind: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        tool: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
    Approval {
        at: u64,
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        summary: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        command: Option<String>,
    },
    ToolCall {
        at: u64,
        call: String,
        name: String,
        arguments: Value,
    },
    ToolResult {
        at: u64,
        call: String,
        is_error: bool,
        content: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        structured_content: Option<Value>,
    },
    ToolRefused {
        at: u64,
        call: String,
        name: String,
        arguments: Value,
        why: String,
    },
    ResourceRead {
        at: u64,
        read: String,
        uri: String,
    },
    ResourceResult {
        at: u64,
        read: String,
        is_error: bool,
        contents: Value,
    },
    Error {
        at: u64,
        kind: String,
        message: String,
    },
    Idle {
        at: u64,
    },
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or(0)
}

/// Blanks any `Bearer <token>` secret in command strings surfaced on approvals.
pub fn blanked(text: &str) -> String {
    const MARK: &str = "bearer ";
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(MARK) {
        let token = at + found + MARK.len();
        out.push_str(&text[at..token]);
        let end = text[token..]
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '\\'))
            .map_or(text.len(), |end| token + end);
        if end > token {
            out.push_str("[blanked]");
        }
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanks_bearer_tokens() {
        assert_eq!(
            blanked(r#"curl -H "Authorization: Bearer secret123" https://x"#),
            r#"curl -H "Authorization: Bearer [blanked]" https://x"#
        );
        assert_eq!(blanked("echo ok"), "echo ok");
    }

    #[test]
    fn serializes_tagged_items() {
        let item = Item::Posted {
            at: 10,
            key: "k1".to_string(),
            text: "hi".to_string(),
        };
        assert_eq!(
            serde_json::to_value(item).unwrap(),
            serde_json::json!({"type":"posted","at":10,"key":"k1","text":"hi"})
        );
    }
}
