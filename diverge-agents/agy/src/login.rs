//! Persisted Google Account OAuth keyring/profile state (`agy_login` table).
//!
//! Mirrors `diverge-agents/codex/src/login.rs`: Antigravity OAuth tokens refresh
//! in place on disk, so the harness reads back updated keyring and auth files
//! after every run and keeps them in the agent's `instance` Postgres database
//! keyed by the SHA-256 of the canonical `auth.files` argument.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest as _, Sha256};
use sqlx::{PgPool, Row as _};

use crate::agent::is_safe_oauth_path;

/// Container home directory where Antigravity CLI stores credentials and config.
pub const HOME_DIR: &str = "/root";

const CREATE: &str = "CREATE TABLE IF NOT EXISTS agy_login (\
    id smallint PRIMARY KEY CHECK (id = 1), \
    argument text NOT NULL, \
    auth jsonb NOT NULL)";
const SELECT: &str = "SELECT argument, auth::text FROM agy_login WHERE id = 1";
const UPSERT: &str = "INSERT INTO agy_login (id, argument, auth) \
    VALUES (1, $1, CAST($2 AS jsonb)) \
    ON CONFLICT (id) DO UPDATE SET argument = EXCLUDED.argument, \
    auth = EXCLUDED.auth";

/// Canonical SHA-256 hex digest of the `auth.files` argument.
fn hash(argument: &BTreeMap<String, String>) -> Result<String, Error> {
    let bytes = diverge_sdk::shared::canonical::bytes(argument).map_err(Error::Json)?;
    let mut out = String::with_capacity(64);
    for byte in Sha256::digest(&bytes) {
        out.push_str(&format!("{byte:02x}"));
    }
    Ok(out)
}

/// Returns the kept OAuth file map if it matches `argument`, otherwise stores
/// and returns `argument`.
pub async fn current(
    pool: &PgPool,
    argument: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, Error> {
    let digest = hash(argument)?;
    sqlx::query(CREATE).execute(pool).await.map_err(Error::Database)?;
    if let Some(row) = sqlx::query(SELECT).fetch_optional(pool).await.map_err(Error::Database)? {
        let kept_for: String = row.get(0);
        if kept_for == digest {
            let kept_json: String = row.get(1);
            return serde_json::from_str(&kept_json).map_err(Error::Json);
        }
    }
    write_row(pool, &digest, argument).await?;
    Ok(argument.clone())
}

/// Persists rotated OAuth files under the hash of `argument`.
pub async fn keep(
    pool: &PgPool,
    argument: &BTreeMap<String, String>,
    left: &BTreeMap<String, String>,
) -> Result<(), Error> {
    let digest = hash(argument)?;
    write_row(pool, &digest, left).await
}

async fn write_row(
    pool: &PgPool,
    digest: &str,
    files: &BTreeMap<String, String>,
) -> Result<(), Error> {
    let encoded = serde_json::to_string(files).map_err(Error::Json)?;
    sqlx::query(UPSERT)
        .bind(digest)
        .bind(encoded)
        .execute(pool)
        .await
        .map_err(Error::Database)?;
    Ok(())
}

/// Writes the base64-encoded OAuth files into `/root`.
pub async fn write_files(files: &BTreeMap<String, String>) -> Result<(), std::io::Error> {
    let root = Path::new(HOME_DIR);
    for (rel, encoded) in files {
        if !is_safe_oauth_path(rel) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid OAuth file path",
            ));
        }
        let bytes = STANDARD.decode(encoded).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid base64 OAuth file")
        })?;
        let target = root.join(rel);
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&target, &bytes).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let _ = tokio::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).await;
        }
    }
    Ok(())
}

/// Reads back updated keyring and OAuth files after a run so rotated refresh
/// tokens survive container restarts.
pub async fn read_back(initial: &BTreeMap<String, String>) -> std::io::Result<BTreeMap<String, String>> {
    let root = PathBuf::from(HOME_DIR);
    let mut tracked: BTreeSet<String> = initial.keys().cloned().collect();

    // Always capture Linux Secret Service keyrings and known Antigravity OAuth caches.
    collect_dir_paths(&root, &root.join(".local/share/keyrings"), &mut tracked).await?;
    for candidate in [
        ".gemini/antigravity/mcp_oauth_tokens.json",
        ".gemini/antigravity-cli/auth.json",
        ".gemini/antigravity/auth.json",
    ] {
        if tokio::fs::try_exists(root.join(candidate)).await.unwrap_or(false) {
            tracked.insert(candidate.to_string());
        }
    }

    let mut out = BTreeMap::new();
    for rel in tracked {
        if !is_safe_oauth_path(&rel) {
            continue;
        }
        match tokio::fs::read(root.join(&rel)).await {
            Ok(bytes) => {
                out.insert(rel, STANDARD.encode(&bytes));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(out)
}

async fn collect_dir_paths(
    root: &Path,
    dir: &Path,
    out: &mut BTreeSet<String>,
) -> std::io::Result<()> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let mut entries = match tokio::fs::read_dir(&current).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if entry.file_type().await?.is_dir() {
                stack.push(path);
            } else if let Ok(rel) = path.strip_prefix(root) {
                let rel_str = rel
                    .components()
                    .filter_map(|c| match c {
                        std::path::Component::Normal(p) => p.to_str(),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("/");
                if is_safe_oauth_path(&rel_str) {
                    out.insert(rel_str);
                }
            }
        }
    }
    Ok(())
}

/// Failure reading or persisting kept OAuth login state.
#[derive(Debug)]
pub enum Error {
    Database(sqlx::Error),
    Json(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Database(error) => write!(f, "kept login database error: {error}"),
            Error::Json(_) => f.write_str("kept login state could not be parsed"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Database(error) => Some(error),
            Error::Json(error) => Some(error),
        }
    }
}

impl Error {
    pub fn message(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": "login",
            "error": self.to_string(),
        })
    }
}
