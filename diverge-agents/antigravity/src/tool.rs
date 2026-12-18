//! Reaching `diverge-tool-antigravity` over the daemon API.

use std::sync::OnceLock;

use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::container_proxy::inside::agent::run::request::Message;
use diverge_sdk::daemon::endpoints::tools::api;
use diverge_sdk::daemon::endpoints::tools::api::server::response::Frame;
use diverge_sdk::shared::containers::api::request::Head;
use diverge_sdk::wire::client::handle::Handle;
use futures_util::StreamExt as _;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::register;

const PING: &str = "/api/ping";
const RUN: &str = "/api/watch";
const ENQUEUE: &str = "/api/enqueue";
const TIMEOUT: u64 = 10;
const REASON: usize = 64 * 1024;

pub fn client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(Client::new)
}

static HANDLE: Mutex<Option<Handle>> = Mutex::const_new(None);

#[derive(Debug)]
pub enum Refused {
    Unregistered,
    Answered(u16, Value),
    Unreached(String),
}

pub async fn handle() -> Result<Handle, String> {
    let mut held = HANDLE.lock().await;
    if let Some(handle) = held.as_ref() {
        return Ok(handle.clone());
    }
    let handle = client().daemon().await.map_err(|error| error.to_string())?;
    *held = Some(handle.clone());
    Ok(handle)
}

pub async fn forget() {
    *HANDLE.lock().await = None;
}

async fn post(path: &str, body: Vec<u8>) -> Result<api::client::execute::ExecuteStream, Refused> {
    let Some(tool) = register::tool() else {
        return Err(Refused::Unregistered);
    };
    let handle = handle().await.map_err(Refused::Unreached)?;
    let request = api::client::request::Frame {
        tool: tool.clone(),
        head: Head {
            method: "POST".to_string(),
            path: path.to_string(),
            headers: vec![
                ("content-type".to_string(), "application/json".to_string()),
                ("content-length".to_string(), body.len().to_string()),
            ],
        },
        relay: None,
    };
    let (mut answers, way) = match api::client::execute::execute(&handle, &request).await {
        Ok(opened) => opened,
        Err(error) => {
            forget().await;
            return Err(Refused::Unreached(error.to_string()));
        }
    };
    if way.body(&body).await.is_err() || way.end().await.is_err() {
        forget().await;
        return Err(Refused::Unreached(
            "the connection to the daemon was lost".to_string(),
        ));
    }
    match answers.next().await {
        Some(Ok(Frame::Head(head))) if head.status == 200 => Ok(answers),
        Some(Ok(Frame::Head(head))) => Err(Refused::Answered(head.status, whole(&mut answers).await)),
        Some(Ok(Frame::NotFound)) => Err(Refused::Unreached(
            "the daemon finds no tool of this agent's".to_string(),
        )),
        Some(Ok(Frame::Forbidden)) => Err(Refused::Unreached(
            "the agent may not reach its tool".to_string(),
        )),
        Some(Ok(Frame::NoApi)) => Err(Refused::Unreached(
            "the tool's image declares no API".to_string(),
        )),
        Some(Ok(Frame::Error(error))) => Err(Refused::Unreached(error.0.to_string())),
        Some(Ok(Frame::Body(_))) => Err(Refused::Unreached(
            "the tool answered a body before a head".to_string(),
        )),
        Some(Err(error)) => Err(Refused::Unreached(error.to_string())),
        None => Err(Refused::Unreached("the tool did not answer".to_string())),
    }
}

async fn whole(answers: &mut api::client::execute::ExecuteStream) -> Value {
    let mut body: Vec<u8> = Vec::new();
    while let Some(Ok(Frame::Body(bytes))) = answers.next().await {
        body.extend_from_slice(&bytes);
        if body.len() > REASON {
            break;
        }
    }
    serde_json::from_slice(&body)
        .unwrap_or_else(|_| json!({ "error": String::from_utf8_lossy(&body) }))
}

fn turn(messages: &[Message], timeout: Option<u64>) -> Result<Vec<u8>, Refused> {
    let Some(agent_name) = register::agent_name() else {
        return Err(Refused::Unregistered);
    };
    let mut body = json!({ "agent_name": agent_name, "messages": messages });
    if let Some(timeout) = timeout {
        body["timeout"] = json!(timeout);
    }
    Ok(body.to_string().into_bytes())
}

pub async fn ping() -> Result<bool, Refused> {
    let mut answers = post(PING, b"{}".to_vec()).await?;
    let answer = whole(&mut answers).await;
    answer
        .get("ready")
        .and_then(Value::as_bool)
        .ok_or_else(|| Refused::Unreached("the tool's ping did not report readiness".to_string()))
}

pub async fn begin() -> Result<api::client::execute::ExecuteStream, Refused> {
    post(RUN, turn(&[], Some(TIMEOUT))?).await
}

pub async fn enqueue(messages: &[Message]) -> Result<(), Refused> {
    let mut answers = post(ENQUEUE, turn(messages, None)?).await?;
    while answers.next().await.is_some() {}
    Ok(())
}
