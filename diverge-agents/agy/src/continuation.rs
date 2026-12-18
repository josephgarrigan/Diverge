//! Persisted Antigravity conversation state across container restarts.
//!
//! Antigravity stores conversation files and artifacts under
//! `/root/.gemini/antigravity/{conversations,brain}` and workspace session index
//! entries under `/root/.gemini/antigravity-cli/cache/last_conversations.json`.

use std::io;
use std::path::{Component, Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

pub const GEMINI_DIR: &str = "/root/.gemini";

const CREATE: &str = "CREATE TABLE IF NOT EXISTS continuation (\
    id smallint PRIMARY KEY CHECK (id = 1), state jsonb NOT NULL)";
const SELECT: &str = "SELECT state FROM continuation WHERE id = 1";
const UPSERT: &str = "INSERT INTO continuation (id, state) VALUES (1, $1) \
    ON CONFLICT (id) DO UPDATE SET state = EXCLUDED.state";

/// Persisted conversation snapshot for resuming `agy --conversation <id>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Continuation {
    pub conversation_id: String,
    pub files: Vec<ContinuationFile>,
}

/// One file belonging to the conversation snapshot, stored binary-safe as base64.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuationFile {
    pub path: String,
    pub content_base64: String,
}

impl Continuation {
    /// Loads the saved continuation row, or `Ok(None)` if this is a fresh agent.
    pub async fn load(pool: &PgPool) -> Result<Option<Self>, Error> {
        sqlx::query(CREATE).execute(pool).await.map_err(Error::Database)?;
        let row: Option<(sqlx::types::Json<serde_json::Value>,)> =
            sqlx::query_as(SELECT).fetch_optional(pool).await.map_err(Error::Database)?;
        match row {
            None => Ok(None),
            Some((state,)) => serde_json::from_value(state.0).map(Some).map_err(Error::Parse),
        }
    }

    /// Saves or replaces the continuation row.
    pub async fn save(&self, pool: &PgPool) -> Result<(), Error> {
        let value = serde_json::to_value(self).map_err(Error::Parse)?;
        sqlx::query(CREATE).execute(pool).await.map_err(Error::Database)?;
        sqlx::query(UPSERT)
            .bind(sqlx::types::Json(value))
            .execute(pool)
            .await
            .map_err(Error::Database)?;
        Ok(())
    }

    /// Restores all continuation files under `/root/.gemini`.
    pub async fn write(&self) -> io::Result<()> {
        let base = Path::new(GEMINI_DIR);
        for file in &self.files {
            if !is_safe_rel(&file.path) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid continuation path",
                ));
            }
            let bytes = STANDARD.decode(&file.content_base64).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid continuation base64")
            })?;
            let target = base.join(&file.path);
            if let Some(parent) = target.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            tokio::fs::write(target, bytes).await?;
        }
        Ok(())
    }

    /// Collects all disk artifacts and conversation records for `conversation_id`.
    pub async fn read(conversation_id: String) -> io::Result<Self> {
        let base = Path::new(GEMINI_DIR);
        let mut files = Vec::new();

        // Conversation database/files matching `<conversation_id>*`
        let conversations = base.join("antigravity").join("conversations");
        if let Ok(mut entries) = tokio::fs::read_dir(&conversations).await {
            while let Some(entry) = entries.next_entry().await? {
                let name = entry.file_name();
                let Some(name) = name.to_str() else { continue };
                if name.starts_with(&conversation_id) {
                    if entry.file_type().await?.is_dir() {
                        collect_tree(base, entry.path(), &mut files).await?;
                    } else {
                        collect_file(base, &entry.path(), &mut files).await?;
                    }
                }
            }
        }

        // Brain artifacts & transcripts for this conversation
        collect_tree(
            base,
            base.join("antigravity").join("brain").join(&conversation_id),
            &mut files,
        )
        .await?;

        // CLI workspace-keyed recent session index
        collect_file(
            base,
            &base.join("antigravity-cli").join("cache").join("last_conversations.json"),
            &mut files,
        )
        .await?;

        Ok(Continuation {
            conversation_id,
            files,
        })
    }
}

fn is_safe_rel(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with('/') || raw.contains('\\') || raw.contains('\0') {
        return false;
    }
    Path::new(raw)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
}

async fn collect_file(
    base: &Path,
    path: &Path,
    files: &mut Vec<ContinuationFile>,
) -> io::Result<()> {
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let Ok(rel) = path.strip_prefix(base) else {
        return Ok(());
    };
    let rel_str = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(p) => p.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    if is_safe_rel(&rel_str) {
        files.push(ContinuationFile {
            path: rel_str,
            content_base64: STANDARD.encode(&bytes),
        });
    }
    Ok(())
}

async fn collect_tree(
    base: &Path,
    root: PathBuf,
    files: &mut Vec<ContinuationFile>,
) -> io::Result<()> {
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_dir() {
                stack.push(entry.path());
            } else {
                collect_file(base, &entry.path(), files).await?;
            }
        }
    }
    Ok(())
}

#[derive(Debug)]
pub enum Error {
    Database(sqlx::Error),
    Parse(serde_json::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Database(error) => write!(f, "continuation database failed: {error}"),
            Error::Parse(error) => write!(f, "continuation failed to parse: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Database(error) => Some(error),
            Error::Parse(error) => Some(error),
        }
    }
}

impl Error {
    pub fn message(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": "continuation",
            "error": self.to_string(),
        })
    }
}
