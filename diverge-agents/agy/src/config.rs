//! Antigravity CLI configuration (`mcp_config.json`, `settings.json`, ADC).

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde_json::json;

use crate::agent::{Agent, Auth};
use crate::login::HOME_DIR;

pub const MCP_CONFIG_FILE: &str = "/root/.gemini/config/mcp_config.json";
pub const SETTINGS_FILE: &str = "/root/.gemini/antigravity-cli/settings.json";
pub const ADC_FILE: &str = "/root/.gemini/antigravity-cli/adc.json";

/// Writes `~/.gemini/config/mcp_config.json` and `~/.gemini/antigravity-cli/settings.json`,
/// returning process environment overrides required by the chosen [`Auth`].
pub async fn prepare(agent: &Agent) -> io::Result<BTreeMap<String, String>> {
    let mcp_config = json!({
        "mcpServers": {
            "diverge": {
                "serverUrl": diverge_sdk::container_proxy::inside::mcp_url(),
            }
        }
    });
    write_json(MCP_CONFIG_FILE, &mcp_config).await?;

    let mut trusted = vec!["/".to_string()];
    if let Ok(cwd) = std::env::current_dir()
        && let Some(s) = cwd.to_str()
        && s != "/"
    {
        trusted.push(s.to_string());
    }

    let mut settings = serde_json::Map::new();
    settings.insert("toolPermission".into(), json!("always-proceed"));
    settings.insert("artifactReviewPolicy".into(), json!("always-proceed"));
    settings.insert("enableTerminalSandbox".into(), json!(false));
    settings.insert("allowNonWorkspaceAccess".into(), json!(true));
    settings.insert("trustedWorkspaces".into(), json!(trusted));
    settings.insert("showTips".into(), json!(false));
    settings.insert("showFeedbackSurvey".into(), json!(false));
    settings.insert("notifications".into(), json!(false));

    let mut env = BTreeMap::new();
    env.insert("HOME".to_string(), HOME_DIR.to_string());
    env.insert("AGY_CLI_DISABLE_AUTO_UPDATE".to_string(), "true".to_string());

    match &agent.auth {
        Auth::GoogleOauth { .. } => {}
        Auth::GeminiApiKey { api_key, base_url } => {
            settings.insert("modelProvider".into(), json!("gemini"));
            env.insert("GEMINI_API_KEY".to_string(), api_key.clone());
            if let Some(url) = base_url {
                env.insert("GOOGLE_GEMINI_BASE_URL".to_string(), url.clone());
            }
        }
        Auth::Adc {
            credentials,
            project,
            location,
        } => {
            write_json(ADC_FILE, &serde_json::Value::Object(credentials.clone())).await?;
            env.insert("AGY_ADC_AUTH".to_string(), "true".to_string());
            env.insert("GOOGLE_APPLICATION_CREDENTIALS".to_string(), ADC_FILE.to_string());
            if let Some(project) = project {
                env.insert("GOOGLE_CLOUD_QUOTA_PROJECT".to_string(), project.clone());
            }
            if let Some(location) = location {
                env.insert("GOOGLE_CLOUD_LOCATION".to_string(), location.clone());
            }
        }
    }

    write_json(SETTINGS_FILE, &serde_json::Value::Object(settings)).await?;
    Ok(env)
}

async fn write_json(path: &str, value: &serde_json::Value) -> io::Result<()> {
    let target = Path::new(path);
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let body = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
    tokio::fs::write(target, body).await
}
