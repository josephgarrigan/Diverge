//! Attested agent-only API beneath `/api`: `/api/ping`, `/api/watch`, `/api/enqueue`.

use std::collections::HashMap;
use std::convert::Infallible;
use std::future::Future;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use diverge_sdk::container_proxy::inside::agent::run::request::Message;
use diverge_sdk::shared::mcp::attestation::Caller;
use futures_util::Stream;
use rmcp::model::{ContentBlock, ResourceContents};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::process::Command;

use crate::caller::caller;
use crate::item::{self, Item};
use crate::store::{self, AgentRecord};
use crate::{agents, desktop, feed, install, register, state, watch};

pub const PING: &str = "/api/ping";
pub const RUN: &str = "/api/watch";
pub const ENQUEUE: &str = "/api/enqueue";

const LEAST_TIMEOUT: u64 = 10;
const LOOK: Duration = Duration::from_secs(1);

static TURN_LOCKS: Mutex<Option<HashMap<String, Arc<tokio::sync::Mutex<()>>>>> = Mutex::new(None);

fn turn_lock(template: &str) -> Arc<tokio::sync::Mutex<()>> {
    let mut guard = TURN_LOCKS.lock().unwrap_or_else(|p| p.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    Arc::clone(
        map.entry(template.to_string())
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
    )
}

async fn serialize_turn<F, Fut, T>(template: &str, f: F) -> T
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = T>,
{
    let lock = turn_lock(template);
    let _guard = lock.lock().await;
    f().await
}

#[derive(Debug, Deserialize)]
pub struct Watching {
    pub agent_name: String,
    #[serde(default)]
    pub timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct Turn {
    pub agent_name: String,
    pub messages: Vec<Message>,
}

type Refusal = (StatusCode, Json<Value>);

fn refused(status: StatusCode, kind: &str, error: &str) -> Refusal {
    (
        status,
        Json(json!({ "kind": kind, "error": error })),
    )
}

fn check_caller(headers: &HeaderMap) -> Result<String, Refusal> {
    let Some(expected_image) = register::agent() else {
        return Err(refused(
            StatusCode::CONFLICT,
            "unregistered",
            "the tool is not registered",
        ));
    };
    let who = caller(headers).map_err(|e| refused(StatusCode::FORBIDDEN, "forbidden", &e))?;
    let Caller::Agent(agent) = who else {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "forbidden",
            "only the attached agent image may call this API",
        ));
    };
    if agent.image.digest != expected_image {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "forbidden",
            "agent image digest does not match this tool",
        ));
    }
    Ok(agent.key.template)
}

async fn resolve_record(template: &str) -> Result<AgentRecord, Refusal> {
    if let Some(record) = store::by_template(template)
        .await
        .map_err(|e| refused(StatusCode::INTERNAL_SERVER_ERROR, "store", &e))?
    {
        return Ok(record);
    }
    agents::sync()
        .await
        .map_err(|e| refused(StatusCode::SERVICE_UNAVAILABLE, "sync", &e))?;
    if agents::taken(template) {
        return Err(refused(
            StatusCode::CONFLICT,
            "agent_name_taken",
            "another agent template already uses this `agent_name`",
        ));
    }
    store::by_template(template)
        .await
        .map_err(|e| refused(StatusCode::INTERNAL_SERVER_ERROR, "store", &e))?
        .ok_or_else(|| {
            refused(
                StatusCode::CONFLICT,
                "unknown_agent",
                "agent template not found or missing `agent_name`",
            )
        })
}

pub async fn ping(headers: HeaderMap) -> Result<Json<Value>, Refusal> {
    let template = check_caller(&headers)?;
    agents::sync()
        .await
        .map_err(|e| refused(StatusCode::SERVICE_UNAVAILABLE, "sync", &e))?;
    let record = resolve_record(&template).await?;
    let signed_in = agents::is_signed_in().await;
    let desktop_state = desktop::status().state;
    let ready = signed_in && desktop_state == "running";
    Ok(Json(json!({
        "agent_name": record.agent_name,
        "signed_in": signed_in,
        "ready": ready,
        "desktop_state": desktop_state,
        "conversation_id": record.conversation_id,
    })))
}

struct OpenWatch {
    template: String,
    run_id: u64,
}

impl Drop for OpenWatch {
    fn drop(&mut self) {
        watch::end(&self.template, self.run_id);
        state::look();
    }
}

pub async fn run(
    headers: HeaderMap,
    Json(body): Json<Watching>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Refusal> {
    let template = check_caller(&headers)?;
    let record = resolve_record(&template).await?;
    if body.agent_name != record.agent_name {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "agent_name",
            "agent_name does not match this template",
        ));
    }
    let Some(timeout_secs) = body.timeout.filter(|t| *t >= LEAST_TIMEOUT) else {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "timeout",
            "`timeout` must be at least 10 seconds",
        ));
    };
    let timeout = Duration::from_secs(timeout_secs);
    let Some((run_id, mut rx)) = watch::open(&template) else {
        return Err(refused(
            StatusCode::CONFLICT,
            "busy",
            "a watch stream is already open for this agent",
        ));
    };

    let guard = OpenWatch {
        template: template.clone(),
        run_id,
    };

    Ok(Sse::new(async_stream::stream! {
        let _guard = guard;
        let mut tick = tokio::time::interval(LOOK);
        let mut idle_sent = false;
        let mut last_error_state: Option<String> = None;
        let mut started = Instant::now();

        loop {
            tokio::select! {
                recv = rx.recv() => {
                    match recv {
                        Ok(item) => {
                            idle_sent = false;
                            started = Instant::now();
                            if let Ok(json_str) = serde_json::to_string(&item) {
                                yield Ok(Event::default().data(json_str));
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                            let err_item = Item::Error {
                                at: item::now(),
                                kind: "lagged".to_string(),
                                message: format!("dropped {skipped} buffered events"),
                            };
                            if let Ok(json_str) = serde_json::to_string(&err_item) {
                                yield Ok(Event::default().data(json_str));
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
                _ = tick.tick() => {
                    let status = desktop::status();
                    if status.state == "failed" {
                        let key = status.detail.clone().unwrap_or_else(|| "failed".to_string());
                        if last_error_state.as_deref() != Some(key.as_str()) {
                            last_error_state = Some(key.clone());
                            let err_item = Item::Error {
                                at: item::now(),
                                kind: "desktop_failed".to_string(),
                                message: key,
                            };
                            if let Ok(json_str) = serde_json::to_string(&err_item) {
                                yield Ok(Event::default().data(json_str));
                            }
                        }
                    } else if status.state == "running" && started.elapsed() >= Duration::from_secs(5) {
                        last_error_state = None;
                    }

                    if !idle_sent && watch::idle(&template, timeout) {
                        idle_sent = true;
                        state::look();
                        if let Ok(json_str) = serde_json::to_string(&Item::Idle { at: item::now() }) {
                            yield Ok(Event::default().data(json_str));
                        }
                    }
                }
            }
        }
    })
    .keep_alive(KeepAlive::default()))
}

pub async fn enqueue(
    headers: HeaderMap,
    Json(turn): Json<Turn>,
) -> Result<Json<Value>, Refusal> {
    let template = check_caller(&headers)?;
    let record = resolve_record(&template).await?;
    if turn.agent_name != record.agent_name {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "agent_name",
            "agent_name does not match this template",
        ));
    }
    if turn.messages.is_empty() {
        return Err(refused(
            StatusCode::BAD_REQUEST,
            "content",
            "at least one message is required",
        ));
    }

    let mut message_texts: Vec<(String, String)> = Vec::with_capacity(turn.messages.len());
    for message in &turn.messages {
        let text = render_text_blocks(&message.content)
            .map_err(|msg| refused(StatusCode::BAD_REQUEST, "content", &msg))?;
        message_texts.push((message.key.clone(), text));
    }

    if !agents::is_signed_in().await {
        return Err(refused(
            StatusCode::CONFLICT,
            "not_signed_in",
            "Google Antigravity is not signed in yet; open the tool frontend to sign in",
        ));
    }

    let Some(bus) = desktop::dbus_address() else {
        return Err(refused(
            StatusCode::SERVICE_UNAVAILABLE,
            "desktop",
            "desktop session bus is not ready yet",
        ));
    };

    let _hold = watch::Hold::new(&template);
    let turn_guard = watch::TurnGuard::new(&template);
    agents::sync_mcp_config().await;

    let combined_prompt = message_texts
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");

    for (key, text) in message_texts {
        watch::emit(
            &template,
            Item::Posted {
                at: item::now(),
                key,
                text,
            },
        );
    }

    // Serialize turns per agent template in FIFO order so overlapping
    // `/api/enqueue` requests never run concurrent `agy` subprocesses on the
    // same conversation, and later queued turns pick up the `conversation_id`
    // saved by the preceding turn.
    let template_owned = template.clone();
    let fallback_conv_id = record.conversation_id.clone();
    let fallback_workspace_path = record.workspace_path.clone();
    let bus_owned = bus.to_string();
    tokio::spawn(async move {
        let _turn = turn_guard;
        serialize_turn(&template_owned, || async {
            feed::set_cli_active(&template_owned, true);
            let latest = store::by_template(&template_owned).await.ok().flatten();
            let conv_id = latest
                .as_ref()
                .and_then(|rec| rec.conversation_id.clone())
                .or(fallback_conv_id);
            let workspace_path = latest
                .as_ref()
                .and_then(|rec| rec.workspace_path.clone())
                .or(fallback_workspace_path);

            if let Err(err) = run_agy_turn(
                &template_owned,
                conv_id,
                workspace_path.as_deref(),
                &combined_prompt,
                &bus_owned,
            )
            .await
            {
                watch::emit(
                    &template_owned,
                    Item::Error {
                        at: item::now(),
                        kind: "agy".to_string(),
                        message: err,
                    },
                );
            }
            if let Ok(Some(rec)) = store::by_template(&template_owned).await
                && let Some(id) = rec.conversation_id.as_deref()
            {
                feed::sync_offset_to_eof(&template_owned, id).await;
            }
            feed::set_cli_active(&template_owned, false);
        })
        .await;
        state::look();
    });

    Ok(Json(json!({ "accepted": true })))
}

async fn run_agy_turn(
    template: &str,
    conversation_id: Option<String>,
    workspace_path: Option<&str>,
    prompt: &str,
    bus: &str,
) -> Result<(), String> {
    let mut cmd = Command::new(install::AGY_BIN);
    cmd.args([
        "-p",
        prompt,
        "--output-format",
        "stream-json",
        "--dangerously-skip-permissions",
    ]);
    if let Some(id) = &conversation_id {
        cmd.args(["--conversation", id]);
    }
    if let Some(ws) = workspace_path
        && std::path::Path::new(ws).is_dir()
    {
        cmd.current_dir(ws);
    }
    cmd.env("HOME", "/root")
        .env("DBUS_SESSION_BUS_ADDRESS", bus)
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn agy: {e}"))?;
    let stdout = child.stdout.take().expect("stdout piped");
    let mut lines = BufReader::new(stdout).lines();

    let mut saved_conv = conversation_id.is_some();
    while let Ok(Some(line)) = lines.next_line().await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };

        if !saved_conv {
            let cid = val
                .get("conversation_id")
                .and_then(Value::as_str)
                .or_else(|| {
                    val.get("step_update")
                        .and_then(|s| s.get("conversation_id"))
                        .and_then(Value::as_str)
                })
                .or_else(|| {
                    val.get("result")
                        .and_then(|r| r.get("conversation_id"))
                        .and_then(Value::as_str)
                });
            if let Some(cid) = cid
                && !cid.is_empty()
            {
                let _ = store::set_conversation(template, cid, None).await;
                saved_conv = true;
            }
        }

        if val.get("event").and_then(Value::as_str) == Some("step_update")
            && let Some(step) = val.get("step_update")
        {
            let step_type = step.get("step_type").and_then(Value::as_str).unwrap_or("");
            if step_type == "agent_response"
                && let Some(delta) = step.get("text_delta").and_then(Value::as_str)
                && !delta.is_empty()
            {
                let id = step
                    .get("step_index")
                    .map(|v| format!("s{v}"))
                    .unwrap_or_else(|| "s0".to_string());
                watch::emit(
                    template,
                    Item::Message {
                        at: item::now(),
                        id,
                        text: delta.to_string(),
                    },
                );
            } else if step_type == "tool" {
                let tool = step
                    .get("tool_name")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let state_str = step.get("state").and_then(Value::as_str).unwrap_or("");
                watch::emit(
                    template,
                    Item::Activity {
                        at: item::now(),
                        kind: "tool".to_string(),
                        tool,
                        label: Some(state_str.to_string()),
                    },
                );
            }
        } else if val.get("event").and_then(Value::as_str) == Some("result")
            && let Some(res) = val.get("result")
            && res.get("status").and_then(Value::as_str) != Some("SUCCESS")
        {
            let err = res
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("agy turn failed")
                .to_string();
            return Err(err);
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("agy exited with {status}"));
    }
    Ok(())
}

fn render_text_blocks(content: &[ContentBlock]) -> Result<String, String> {
    if content.is_empty() {
        return Err("a message needs content".to_string());
    }
    let mut parts = Vec::with_capacity(content.len());
    for block in content {
        match block {
            ContentBlock::Text(t) => parts.push(t.text.clone()),
            ContentBlock::Resource(embedded) => match &embedded.resource {
                ResourceContents::TextResourceContents { text, .. } => parts.push(text.clone()),
                _ => return Err("only text and text-resource content blocks are supported".to_string()),
            },
            ContentBlock::ResourceLink(link) => {
                parts.push(format!("{} <{}>", link.name, link.uri));
            }
            _ => return Err("only text content is supported by the Antigravity tool".to_string()),
        }
    }
    Ok(parts.join("\n"))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tokio::sync::Barrier;

    use super::*;

    #[tokio::test]
    async fn enqueued_turns_for_same_template_run_strictly_sequentially() {
        let template = "seq-test-agent";
        let active = Arc::new(AtomicUsize::new(0));
        let max_active = Arc::new(AtomicUsize::new(0));
        let order = Arc::new(Mutex::new(Vec::new()));

        let mut handles = Vec::new();
        for step in 0..4 {
            let active = Arc::clone(&active);
            let max_active = Arc::clone(&max_active);
            let order = Arc::clone(&order);
            handles.push(tokio::spawn(async move {
                serialize_turn(template, || async move {
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    max_active.fetch_max(now, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    order.lock().unwrap().push(step);
                    active.fetch_sub(1, Ordering::SeqCst);
                })
                .await;
            }));
            // Yield briefly so spawn queue registers tasks deterministically.
            tokio::task::yield_now().await;
        }

        for h in handles {
            h.await.expect("task joins");
        }
        assert_eq!(max_active.load(Ordering::SeqCst), 1);
        assert_eq!(order.lock().unwrap().len(), 4);
    }

    #[tokio::test]
    async fn different_templates_do_not_block_each_other() {
        let barrier = Arc::new(Barrier::new(2));
        let b1 = Arc::clone(&barrier);
        let b2 = Arc::clone(&barrier);

        let t1 = tokio::spawn(serialize_turn("tpl-alpha", move || async move {
            b1.wait().await;
        }));
        let t2 = tokio::spawn(serialize_turn("tpl-beta", move || async move {
            b2.wait().await;
        }));

        tokio::time::timeout(Duration::from_secs(2), async {
            t1.await.unwrap();
            t2.await.unwrap();
        })
        .await
        .expect("distinct templates should run concurrently without deadlock");
    }
}
