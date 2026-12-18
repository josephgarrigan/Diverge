//! Eager transcript watcher: observes GUI-originated user prompts, assistant
//! responses, tool steps, and approval prompts in Antigravity's
//! `transcript.jsonl` when no `api::enqueue` turn owns the conversation.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use crate::item::{self, Item};
use crate::{store, watch};

const POLL: Duration = Duration::from_secs(1);

struct Cursor {
    offset: u64,
    suppress_until_idle: bool,
}

static CURSORS: Mutex<Option<HashMap<String, Cursor>>> = Mutex::new(None);

fn transcript_path(conversation_id: &str) -> PathBuf {
    PathBuf::from(format!(
        "/root/.gemini/antigravity/brain/{conversation_id}/.system_generated/logs/transcript.jsonl"
    ))
}

/// Marks whether an `api::enqueue` `agy` subprocess currently drives this
/// template so `feed` skips echoing lines already streamed by `api.rs`.
pub fn set_cli_active(template: &str, active: bool) {
    let mut guard = CURSORS.lock().unwrap_or_else(|p| p.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let cursor = map.entry(template.to_string()).or_insert(Cursor {
        offset: 0,
        suppress_until_idle: false,
    });
    cursor.suppress_until_idle = active;
}

pub async fn sync_offset_to_eof(template: &str, conversation_id: &str) {
    let path = transcript_path(conversation_id);
    let len = tokio::fs::metadata(&path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);
    let mut guard = CURSORS.lock().unwrap_or_else(|p| p.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let cursor = map.entry(template.to_string()).or_insert(Cursor {
        offset: len,
        suppress_until_idle: false,
    });
    cursor.offset = len;
}

pub async fn run() {
    loop {
        if let Ok(records) = store::all().await {
            for record in records {
                let Some(conv_id) = record.conversation_id.as_deref() else {
                    continue;
                };
                poll_one(&record.template, conv_id).await;
            }
        }
        tokio::time::sleep(POLL).await;
    }
}

async fn poll_one(template: &str, conversation_id: &str) {
    let path = transcript_path(conversation_id);
    let Ok(bytes) = tokio::fs::read(&path).await else {
        return;
    };
    let len = bytes.len() as u64;

    let (start, suppressed) = {
        let mut guard = CURSORS.lock().unwrap_or_else(|p| p.into_inner());
        let map = guard.get_or_insert_with(HashMap::new);
        let cursor = map.entry(template.to_string()).or_insert(Cursor {
            offset: len,
            suppress_until_idle: false,
        });
        if len < cursor.offset {
            cursor.offset = 0;
        }
        let s = cursor.offset as usize;
        cursor.offset = len;
        (s, cursor.suppress_until_idle)
    };

    if suppressed || start >= bytes.len() {
        return;
    }

    let slice = String::from_utf8_lossy(&bytes[start..]);
    for line in slice.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        for item in parse_transcript_entry(&value) {
            watch::emit(template, item);
        }
    }
}

/// Converts a single `transcript.jsonl` JSON record into zero or more [`Item`]s.
pub fn parse_transcript_entry(entry: &Value) -> Vec<Item> {
    let at = item::now();
    let kind = entry
        .get("type")
        .or_else(|| entry.get("role"))
        .and_then(Value::as_str)
        .unwrap_or("other");

    if entry
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("waiting_approval") || s.eq_ignore_ascii_case("pending_approval"))
        || kind == "approval"
    {
        let id = entry
            .get("id")
            .or_else(|| entry.get("step_index"))
            .map(|v| v.to_string().trim_matches('"').to_string())
            .unwrap_or_else(|| format!("ap-{}", at));
        let summary = entry
            .get("summary")
            .or_else(|| entry.get("tool_name"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let reason = entry
            .get("reason")
            .or_else(|| entry.get("message"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let command = entry
            .get("command")
            .and_then(Value::as_str)
            .map(item::blanked);
        let status = entry
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| Some("pending".to_string()));
        return vec![Item::Approval {
            at,
            id,
            summary,
            reason,
            status,
            command,
        }];
    }

    match kind {
        "user" | "user_input" => {
            if let Some(text) = extract_text(entry) {
                let id = entry
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("gui")
                    .to_string();
                vec![Item::Typed { at, id, text }]
            } else {
                Vec::new()
            }
        }
        "assistant" | "model" | "agent_response" => {
            if let Some(text) = extract_text(entry) {
                let id = entry
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("gui")
                    .to_string();
                vec![Item::Message { at, id, text }]
            } else {
                Vec::new()
            }
        }
        "tool" | "tool_use" => {
            let tool = entry
                .get("tool_name")
                .or_else(|| entry.get("name"))
                .and_then(Value::as_str)
                .map(str::to_string);
            vec![Item::Activity {
                at,
                kind: "tool".to_string(),
                tool,
                label: Some("desktop tool execution".to_string()),
            }]
        }
        _ => Vec::new(),
    }
}

fn extract_text(entry: &Value) -> Option<String> {
    if let Some(s) = entry.get("text").and_then(Value::as_str)
        && !s.is_empty()
    {
        return Some(s.to_string());
    }
    if let Some(s) = entry.get("content").and_then(Value::as_str)
        && !s.is_empty()
    {
        return Some(s.to_string());
    }
    if let Some(arr) = entry.get("content").and_then(Value::as_array) {
        let joined: Vec<&str> = arr
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .collect();
        if !joined.is_empty() {
            return Some(joined.join("\n"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_gui_user_assistant_and_approval_entries() {
        let u = parse_transcript_entry(&json!({"role":"user","id":"u1","text":"hello"}));
        assert!(matches!(&u[0], Item::Typed { text, .. } if text == "hello"));

        let a = parse_transcript_entry(&json!({"role":"assistant","id":"a1","content":[{"type":"text","text":"hi there"}]}));
        assert!(matches!(&a[0], Item::Message { text, .. } if text == "hi there"));

        let p = parse_transcript_entry(&json!({"type":"approval","id":"p1","summary":"Run rm","command":"Authorization: Bearer secret","status":"pending"}));
        assert!(matches!(&p[0], Item::Approval { command: Some(cmd), .. } if cmd.contains("[blanked]")));
    }
}
