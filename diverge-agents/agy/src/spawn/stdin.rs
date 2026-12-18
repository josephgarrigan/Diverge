//! Input conversion and NDJSON formatting for `agy --input-format stream-json`.

use std::io;

use rmcp::model::{ContentBlock, ResourceContents};
use serde::Serialize;
use serde_json::Value;
use tokio::io::AsyncWriteExt as _;
use tokio::process::ChildStdin;

/// One text block in `agy`'s `stream-json` input format (`text` is the only
/// supported block type).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextBlock {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub text: String,
}

#[derive(Debug, Serialize)]
struct UserEvent<'a> {
    event: &'static str,
    message: UserMessage<'a>,
}

#[derive(Debug, Serialize)]
struct UserMessage<'a> {
    content: &'a [TextBlock],
}

fn unsupported(kind: &str) -> Value {
    serde_json::json!({
        "kind": "content",
        "error": format!("{kind} content is not supported by agy stream-json input"),
    })
}

/// Converts MCP content blocks to `agy` text blocks, refusing unsupported
/// binary modalities (`image`, `audio`, non-text embedded resources).
pub fn blocks(content: &[ContentBlock]) -> Result<Vec<TextBlock>, Value> {
    if content.is_empty() {
        return Err(serde_json::json!({
            "kind": "content",
            "error": "a message needs content",
        }));
    }
    let mut out = Vec::with_capacity(content.len());
    for block in content {
        let text = match block {
            ContentBlock::Text(text) => text.text.clone(),
            ContentBlock::Image(_) => return Err(unsupported("image")),
            ContentBlock::Audio(_) => return Err(unsupported("audio")),
            ContentBlock::Resource(embedded) => match &embedded.resource {
                ResourceContents::TextResourceContents { text, .. } => text.clone(),
                ResourceContents::BlobResourceContents { .. } => {
                    return Err(unsupported("binary resource"));
                }
                _ => return Err(unsupported("unknown resource")),
            },
            ContentBlock::ResourceLink(link) => format!("{} <{}>", link.name, link.uri),
            _ => return Err(unsupported("unknown")),
        };
        out.push(TextBlock { kind: "text", text });
    }
    Ok(out)
}

/// Serializes one `user` NDJSON input line for `agy --input-format stream-json`.
pub fn user_message_line(blocks: &[TextBlock]) -> String {
    let payload = UserEvent {
        event: "user",
        message: UserMessage { content: blocks },
    };
    let mut line = serde_json::to_string(&payload).expect("user event serializes");
    line.push('\n');
    line
}

pub async fn write_lines(stdin: &mut ChildStdin, lines: &str) -> io::Result<()> {
    stdin.write_all(lines.as_bytes()).await?;
    stdin.flush().await
}
