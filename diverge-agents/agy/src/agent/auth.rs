//! How Antigravity CLI logs in: Google Account OAuth (persisted across
//! refreshes), Gemini API key, or Google Cloud ADC.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The authentication method and credential for `agy`.
///
/// [`fmt::Debug`] prints only the method name and never logs any token,
/// key, or file payload.
#[derive(Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum Auth {
    /// Google Account OAuth state files (token profile / Linux keyring files),
    /// keyed by relative path under `/root` (`~/.gemini/...` or
    /// `~/.local/share/keyrings/...`) with base64-encoded file contents.
    ///
    /// Restored into `/root` before each run and read back after each run
    /// into the agent's `instance` database so rotated refresh tokens survive
    /// across runs and container restarts.
    GoogleOauth {
        /// Map of relative path (under `.gemini/` or `.local/share/keyrings/`)
        /// to base64-encoded bytes. Must be non-empty.
        files: BTreeMap<String, String>,
    },
    /// Direct Gemini Developer API key (`GEMINI_API_KEY` + `modelProvider = "gemini"`).
    GeminiApiKey {
        /// The Gemini API key. Must be non-empty.
        api_key: String,
        /// Optional custom Gemini-compatible base URL (`GOOGLE_GEMINI_BASE_URL`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base_url: Option<String>,
    },
    /// Google Cloud Application Default Credentials (`AGY_ADC_AUTH=true`).
    Adc {
        /// Authorized user or service-account ADC JSON object written to
        /// `/root/.gemini/antigravity-cli/adc.json` (`GOOGLE_APPLICATION_CREDENTIALS`).
        credentials: Map<String, Value>,
        /// Optional quota project (`GOOGLE_CLOUD_QUOTA_PROJECT`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project: Option<String>,
        /// Optional Google Cloud location (`GOOGLE_CLOUD_LOCATION`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        location: Option<String>,
    },
}

impl Auth {
    /// Wire tag of this authentication method.
    pub const fn method(&self) -> &'static str {
        match self {
            Auth::GoogleOauth { .. } => "google_oauth",
            Auth::GeminiApiKey { .. } => "gemini_api_key",
            Auth::Adc { .. } => "adc",
        }
    }

    /// Validate credentials and path constraints without leaking values.
    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Auth::GoogleOauth { files } => {
                if files.is_empty() {
                    return Err("`auth.files` is required for `google_oauth` and cannot be empty");
                }
                for (path, encoded) in files {
                    if !is_safe_oauth_path(path) {
                        return Err("`auth.files` keys must be safe relative paths under `.gemini/` or `.local/share/keyrings/`");
                    }
                    if STANDARD.decode(encoded).is_err() {
                        return Err("`auth.files` values must be valid standard base64");
                    }
                }
                Ok(())
            }
            Auth::GeminiApiKey { api_key, base_url } => {
                if api_key.trim().is_empty() {
                    return Err("`auth.api_key` is required and cannot be empty");
                }
                if let Some(url) = base_url
                    && url.trim().is_empty()
                {
                    return Err("`auth.base_url`, when set, cannot be empty");
                }
                Ok(())
            }
            Auth::Adc { credentials, .. } => {
                if credentials.is_empty() {
                    return Err("`auth.credentials` is required for `adc` and cannot be empty");
                }
                Ok(())
            }
        }
    }
}

/// Checks that a relative OAuth state path stays strictly inside
/// `.gemini/` or `.local/share/keyrings/` with no traversal components.
pub fn is_safe_oauth_path(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with('/') || raw.contains('\\') || raw.contains('\0') {
        return false;
    }
    let mut parts = Vec::new();
    for component in Path::new(raw).components() {
        match component {
            Component::Normal(part) => {
                let Some(s) = part.to_str() else {
                    return false;
                };
                parts.push(s);
            }
            _ => return false,
        }
    }
    if parts.len() < 2 {
        return false;
    }
    matches!(parts.first().copied(), Some(".gemini"))
        || (parts.len() >= 4 && parts[0] == ".local" && parts[1] == "share" && parts[2] == "keyrings")
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Auth").field("method", &self.method()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oauth_path_validation_allows_only_expected_subtrees() {
        assert!(is_safe_oauth_path(".gemini/antigravity/mcp_oauth_tokens.json"));
        assert!(is_safe_oauth_path(".local/share/keyrings/login.keyring"));
        assert!(!is_safe_oauth_path("../.ssh/id_rsa"));
        assert!(!is_safe_oauth_path("/root/.gemini/auth.json"));
        assert!(!is_safe_oauth_path(".gemini"));
        assert!(!is_safe_oauth_path(".local/share/other/file"));
        assert!(!is_safe_oauth_path(".gemini\\sub\\file"));
    }

    #[test]
    fn debug_redacts_credentials() {
        let mut files = BTreeMap::new();
        files.insert(
            ".gemini/antigravity/auth.json".to_string(),
            STANDARD.encode("secret-refresh-token"),
        );
        let oauth = Auth::GoogleOauth { files };
        let rendered = format!("{oauth:?}");
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("google_oauth"));

        let key = Auth::GeminiApiKey {
            api_key: "AIzaSecretKey123".to_string(),
            base_url: None,
        };
        let rendered = format!("{key:?}");
        assert!(!rendered.contains("AIzaSecretKey123"));
        assert!(rendered.contains("gemini_api_key"));
    }
}
