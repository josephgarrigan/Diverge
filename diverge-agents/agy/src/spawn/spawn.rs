//! Spawning `agy --input-format stream-json --output-format stream-json` and
//! streaming Diverge chunks.

use std::collections::BTreeMap;
use std::io;
use std::process::Stdio;

use diverge_sdk::container_proxy::inside::agent::run::request::Message;
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, user_parts,
};
use futures_util::Stream;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::process;

use crate::agent::{Agent, Auth};
use crate::claim::Claim;
use crate::response::{Converter, StreamEvent};

use super::echoes;
use super::error;
use super::install::{self, AGY_BIN};
use super::session_id;
use super::stdin;
use super::writer::{self, OpenWriter};

/// Spawns `agy` for one multi-turn streaming run (initial prompt + any
/// concurrent `/enqueue` turns until no turns remain pending).
pub async fn spawn(
    agent: Agent,
    conversation_id: Option<String>,
    messages: Vec<Message>,
    blocks: Vec<stdin::TextBlock>,
    env: BTreeMap<String, String>,
    claim: Claim,
) -> io::Result<impl Stream<Item = Result<AgenticLoopChunk, error::Error>> + Send> {
    if let Err(error) = install::installed().await {
        return Err(io::Error::other(error.clone()));
    }

    let mut args = vec![
        "--input-format".to_string(),
        "stream-json".to_string(),
        "--output-format".to_string(),
        "stream-json".to_string(),
        "--dangerously-skip-permissions".to_string(),
    ];
    if let Some(model) = &agent.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }
    if let Some(effort) = agent.effort {
        args.push("--effort".to_string());
        args.push(effort.as_str().to_string());
    }
    if let Some(custom_agent) = &agent.agent {
        args.push("--agent".to_string());
        args.push(custom_agent.clone());
    }
    if let Some(id) = &conversation_id {
        args.push("--conversation".to_string());
        args.push(id.clone());
    }

    let mut command = match &agent.auth {
        Auth::GoogleOauth { .. } => {
            // Boot a dedicated D-Bus session with an unlocked Secret Service
            // keyring so `agy` can read and refresh OAuth tokens headlessly.
            let mut cmd = process::Command::new("dbus-run-session");
            cmd.arg("--")
                .arg("sh")
                .arg("-c")
                .arg(format!(
                    "printf '' | gnome-keyring-daemon --unlock --components=secrets >/dev/null 2>&1 || true; exec {AGY_BIN} \"$@\""
                ))
                .arg("_");
            cmd.args(&args);
            cmd
        }
        Auth::GeminiApiKey { .. } | Auth::Adc { .. } => {
            let mut cmd = process::Command::new(AGY_BIN);
            cmd.args(&args);
            cmd
        }
    };

    for (k, v) in env {
        command.env(k, v);
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true);

    let mut child = command.spawn()?;
    let mut child_stdin = child.stdin.take().expect("stdin piped above");
    let child_stdout = child.stdout.take().expect("stdout piped above");

    // Push initial sentinel before writing so any `user_input` step stays 1:1.
    echoes::ECHOES.lock().await.clear();
    echoes::ECHOES.lock().await.push_back(None);
    if let Err(err) = stdin::write_lines(&mut child_stdin, &stdin::user_message_line(&blocks)).await
    {
        echoes::ECHOES.lock().await.clear();
        return Err(err);
    }

    *writer::WRITER.lock().await = Some(OpenWriter {
        stdin: child_stdin,
        pending_turns: 1,
    });

    Ok(read(child_stdout, child, claim, messages))
}

fn read(
    child_stdout: process::ChildStdout,
    child: process::Child,
    claim: Claim,
    messages: Vec<Message>,
) -> impl Stream<Item = Result<AgenticLoopChunk, error::Error>> + Send {
    let teardown = Teardown { claim: Some(claim) };
    async_stream::stream! {
        let _teardown = teardown;
        let mut child = child;
        let mut lines = BufReader::new(child_stdout).lines();
        let mut converter = Converter::default();
        let mut chunks: Vec<AgenticLoopChunk> = Vec::new();
        let mut session_seen = false;
        let mut terminal_seen = false;

        // Emit the initial turn's user parts immediately once the prompt is handed off.
        for message in messages {
            for chunk in user_parts(&message.key, message.content) {
                yield Ok(chunk);
            }
        }

        while let Ok(Some(line)) = lines.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            let record = match serde_json::from_str::<StreamEvent>(&line) {
                Ok(record) => record,
                Err(parse) => {
                    yield Err(error::Error::Parse(parse));
                    continue;
                }
            };

            if !session_seen {
                let observed = match &record {
                    StreamEvent::Init { conversation_id, .. } => Some(conversation_id.as_str()),
                    StreamEvent::StepUpdate { step_update } => {
                        Some(step_update.conversation_id.as_str())
                    }
                    StreamEvent::Result { result } => Some(result.conversation_id.as_str()),
                };
                if let Some(id) = observed
                    && !id.is_empty()
                {
                    session_id::remember(id.to_string()).await;
                    session_seen = true;
                }
            }

            if let StreamEvent::StepUpdate { step_update } = &record
                && step_update.step_type == "user_input"
                && step_update.state == "DONE"
                && let Some(Some(batch)) = echoes::ECHOES.lock().await.pop_front()
            {
                for message in batch {
                    chunks.extend(user_parts(&message.key, message.content));
                }
            }

            if let StreamEvent::Result { result } = &record {
                terminal_seen = true;
                {
                    let mut guard = writer::WRITER.lock().await;
                    if let Some(open) = guard.as_mut() {
                        open.pending_turns = open.pending_turns.saturating_sub(1);
                        if open.pending_turns == 0 {
                            *guard = None;
                        }
                    }
                }
                if result.status != "SUCCESS" {
                    yield Err(error::Error::Result(result.clone()));
                }
            }

            converter.convert(record, &mut chunks);
            for chunk in chunks.drain(..) {
                yield Ok(chunk);
            }
        }

        close().await;
        if let Ok(status) = child.wait().await
            && !terminal_seen
            && !status.success()
        {
            yield Err(error::Error::UnexpectedExit(format!("exit status {status}")));
        }
    }
}

async fn close() {
    *writer::WRITER.lock().await = None;
    echoes::ECHOES.lock().await.clear();
}

struct Teardown {
    claim: Option<Claim>,
}

impl Drop for Teardown {
    fn drop(&mut self) {
        let claim = self.claim.take();
        if let Some(claim) = &claim {
            claim.settling();
        }
        tokio::spawn(async move {
            close().await;
            drop(claim);
        });
    }
}
