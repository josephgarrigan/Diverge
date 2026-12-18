//! Syncing attached `antigravity` agent templates from the daemon,
//! writing `~/.gemini/config/mcp_config.json`, checking sign-in status,
//! and resolving the tool's public exposed URL.

use std::collections::{HashMap, HashSet};
use std::process::Stdio;
use std::sync::{Mutex, RwLock};

use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::daemon::endpoints::{agents, tools};
use diverge_sdk::daemon::expose::Door;
use diverge_sdk::wire::client::handle::Handle;
use futures_util::StreamExt as _;
use serde_json::{Map, Value, json};
use tokio::process::Command;
use tokio::sync::Mutex as AsyncMutex;

use crate::{desktop, install, register, store};

const MCP_CONFIG_FILE: &str = "/root/.gemini/config/mcp_config.json";

static HANDLE: AsyncMutex<Option<Handle>> = AsyncMutex::const_new(None);
static ADDRESS: RwLock<Option<String>> = RwLock::new(None);
static TAKEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);

pub async fn handle() -> Result<Handle, String> {
    let mut held = HANDLE.lock().await;
    if let Some(h) = held.as_ref() {
        return Ok(h.clone());
    }
    let h = Client::new()
        .daemon()
        .await
        .map_err(|error| error.to_string())?;
    *held = Some(h.clone());
    Ok(h)
}

pub async fn forget() {
    *HANDLE.lock().await = None;
}

pub fn taken(template: &str) -> bool {
    TAKEN
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.contains(template)))
        .unwrap_or(false)
}

/// Checks whether Google Antigravity is signed in on the container's desktop
/// session using `agy login --status` on the desktop D-Bus bus.
pub async fn is_signed_in() -> bool {
    let Some(bus) = desktop::dbus_address() else {
        return false;
    };
    if !tokio::fs::try_exists(install::AGY_BIN)
        .await
        .unwrap_or(false)
    {
        return false;
    }
    Command::new(install::AGY_BIN)
        .args(["login", "--status"])
        .env("HOME", "/root")
        .env("DBUS_SESSION_BUS_ADDRESS", bus)
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}

pub async fn sync() -> Result<(), String> {
    let Some(own) = register::own() else {
        return Err("the tool is not registered".to_string());
    };
    let handle = handle().await?;
    let mut filter = agents::list::client::request::Filter::default();
    filter.tool_templates.push(own.template.clone());
    let req = agents::list::client::request::Frame {
        filter,
        count: None,
        relay: None,
    };

    let (mut stream, _cancel) = match agents::list::client::execute::execute(&handle, &req).await {
        Ok(opened) => opened,
        Err(error) => {
            forget().await;
            return Err(error.to_string());
        }
    };

    let mut attached: HashMap<String, u64> = HashMap::new();
    while let Some(frame) = stream.next().await {
        match frame {
            Ok(agents::list::server::response::Frame::Added(agent))
            | Ok(agents::list::server::response::Frame::Changed(agent)) => {
                attached
                    .entry(agent.template)
                    .and_modify(|idx| {
                        if agent.index > *idx {
                            *idx = agent.index;
                        }
                    })
                    .or_insert(agent.index);
            }
            Ok(agents::list::server::response::Frame::Listed) => break,
            Ok(agents::list::server::response::Frame::Forbidden) => {
                return Err("the tool is forbidden from listing its agents".to_string());
            }
            Ok(agents::list::server::response::Frame::Error(error)) => {
                return Err(error.0.to_string());
            }
            Ok(agents::list::server::response::Frame::Removed(_)) => {}
            Err(error) => return Err(error.to_string()),
        }
    }

    let previous = store::all().await?;
    let mut taken_set = HashSet::new();
    for (template, index) in &attached {
        let Some(name) = template_agent_name(&handle, template).await else {
            continue;
        };
        if store::keep(template, &name, *index).await? == store::Kept::Taken {
            eprintln!("agent template {template} names {name:?}, which is already taken");
            taken_set.insert(template.clone());
        }
    }

    for record in previous {
        if !attached.contains_key(&record.template) {
            store::remove(&record.template).await?;
            crate::watch::forget(&record.template);
            eprintln!(
                "agent {:?} removed: its template is no longer attached",
                record.agent_name
            );
        }
    }

    if let Ok(mut held) = TAKEN.lock() {
        *held = Some(taken_set);
    }

    let _ = address().await;
    sync_mcp_config().await;
    Ok(())
}

async fn template_agent_name(handle: &Handle, template: &str) -> Option<String> {
    let req = agents::templates::get::client::request::Frame {
        id: template.to_string(),
        arguments: true,
        relay: None,
    };
    let found = match agents::templates::get::client::execute::execute(handle, &req).await {
        Ok(agents::templates::get::server::response::Frame::Found(found)) => found,
        Ok(_) => return None,
        Err(_) => {
            forget().await;
            return None;
        }
    };
    found
        .template
        .arguments
        .as_ref()?
        .get("agent_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub async fn address() -> Option<String> {
    if let Some(addr) = ADDRESS.read().ok().and_then(|a| a.clone()) {
        return Some(addr);
    }
    let own = register::own()?;
    let handle = handle().await.ok()?;
    let req = tools::get::client::request::Frame {
        tool: own.clone(),
        arguments: false,
        relay: None,
    };
    let found = match tools::get::client::execute::execute(&handle, &req).await {
        Ok(tools::get::server::response::Frame::Found(found)) => found,
        Ok(_) => return None,
        Err(_) => {
            forget().await;
            return None;
        }
    };
    let url = found
        .exposures
        .iter()
        .find(|e| e.door == Door::Api)
        .and_then(|e| e.url.clone())?;
    let clean = url.trim_end_matches('/').to_string();
    if let Ok(mut held) = ADDRESS.write() {
        *held = Some(clean.clone());
    }
    Some(clean)
}

/// Syncs `diverge-<agent_name>` MCP entries into `/root/.gemini/config/mcp_config.json`
/// so both the Antigravity App desktop and `agy` CLI have each attached agent's
/// Diverge tools configured natively.
pub async fn sync_mcp_config() {
    let Some(base_url) = address().await else {
        return;
    };
    let Ok(records) = store::all().await else {
        return;
    };

    let mut root = match tokio::fs::read_to_string(MCP_CONFIG_FILE).await {
        Ok(text) => serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!({})),
        Err(_) => json!({}),
    };
    if !root.is_object() {
        root = json!({});
    }
    let servers = root
        .as_object_mut()
        .expect("object")
        .entry("mcpServers")
        .or_insert_with(|| json!({}));
    if !servers.is_object() {
        *servers = json!({});
    }
    let map = servers.as_object_mut().expect("object");
    map.retain(|k, _| !k.starts_with("diverge-"));
    for record in &records {
        let server_name = format!("diverge-{}", record.agent_name);
        let mut headers = Map::new();
        headers.insert(
            "Authorization".to_string(),
            json!(format!("Bearer {}", record.api_key)),
        );
        map.insert(
            server_name,
            json!({
                "serverUrl": format!("{base_url}/mcp"),
                "headers": headers,
            }),
        );
    }

    if let Some(parent) = std::path::Path::new(MCP_CONFIG_FILE).parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    if let Ok(rendered) = serde_json::to_string_pretty(&root) {
        let _ = tokio::fs::write(MCP_CONFIG_FILE, rendered).await;
    }
}

pub async fn instruction(agent: &store::AgentRecord) -> String {
    let name = &agent.agent_name;
    let key = &agent.api_key;
    let Some(base_url) = address().await else {
        return "The tool's public address is not known yet: refresh in a moment.".to_string();
    };
    [
        format!("Agent `{name}` is connected via ~/.gemini/config/mcp_config.json as `diverge-{name}`."),
        format!("MCP URL: {base_url}/mcp"),
        format!("Authorization: Bearer {key}"),
        format!("Every tool on `diverge-{name}` takes {{\"agent_name\": \"{name}\", \"arguments\": {{...}}}}."),
    ]
    .join("\n")
}
