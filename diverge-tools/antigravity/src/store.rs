//! `template`-scoped Postgres store for attached Antigravity agents.

use diverge_sdk::container_proxy::inside::{Client, Scope};
use sqlx::PgPool;
use tokio::sync::OnceCell;

const CREATE: &str = "CREATE TABLE IF NOT EXISTS antigravity_agents (\
    template text PRIMARY KEY, \
    agent_name text NOT NULL UNIQUE, \
    api_key text NOT NULL UNIQUE, \
    agent_index bigint NOT NULL, \
    conversation_id text, \
    workspace_path text)";

#[derive(Debug, Clone)]
pub struct AgentRecord {
    pub template: String,
    pub agent_name: String,
    pub api_key: String,
    pub agent_index: u64,
    pub conversation_id: Option<String>,
    pub workspace_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Held,
    Taken,
}

type Row = (String, String, String, i64, Option<String>, Option<String>);

fn from_row(row: Row) -> AgentRecord {
    AgentRecord {
        template: row.0,
        agent_name: row.1,
        api_key: row.2,
        agent_index: row.3.max(0) as u64,
        conversation_id: row.4,
        workspace_path: row.5,
    }
}

pub async fn pool() -> Result<&'static PgPool, String> {
    static POOL: OnceCell<PgPool> = OnceCell::const_new();
    POOL.get_or_try_init(|| async {
        let client = Client::new();
        let url = client.postgres_url(Scope::Template);
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(4)
            .connect(&url)
            .await
            .map_err(|error| error.to_string())?;
        sqlx::query(CREATE)
            .execute(&pool)
            .await
            .map_err(|error| error.to_string())?;
        Ok::<_, String>(pool)
    })
    .await
}

async fn random_key() -> Result<String, String> {
    use tokio::io::AsyncReadExt as _;
    let mut bytes = [0u8; 32];
    let mut source = tokio::fs::File::open("/dev/urandom")
        .await
        .map_err(|error| format!("the system's randomness could not be opened: {error}"))?;
    source
        .read_exact(&mut bytes)
        .await
        .map_err(|error| format!("the system's randomness could not be read: {error}"))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub async fn all() -> Result<Vec<AgentRecord>, String> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT template, agent_name, api_key, agent_index, conversation_id, workspace_path \
         FROM antigravity_agents ORDER BY agent_name",
    )
    .fetch_all(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(rows.into_iter().map(from_row).collect())
}

pub async fn by_template(template: &str) -> Result<Option<AgentRecord>, String> {
    let row: Option<Row> = sqlx::query_as(
        "SELECT template, agent_name, api_key, agent_index, conversation_id, workspace_path \
         FROM antigravity_agents WHERE template = $1",
    )
    .bind(template)
    .fetch_optional(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(row.map(from_row))
}

pub async fn by_key(key: &str) -> Result<Option<AgentRecord>, String> {
    let row: Option<Row> = sqlx::query_as(
        "SELECT template, agent_name, api_key, agent_index, conversation_id, workspace_path \
         FROM antigravity_agents WHERE api_key = $1",
    )
    .bind(key)
    .fetch_optional(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(row.map(from_row))
}

pub async fn keep(template: &str, agent_name: &str, agent_index: u64) -> Result<Kept, String> {
    let pool = pool().await?;
    let updated = sqlx::query("UPDATE antigravity_agents SET agent_index = $2 WHERE template = $1")
        .bind(template)
        .bind(agent_index as i64)
        .execute(pool)
        .await
        .map_err(|error| error.to_string())?;
    if updated.rows_affected() > 0 {
        return Ok(Kept::Held);
    }
    let inserted = sqlx::query(
        "INSERT INTO antigravity_agents (template, agent_name, api_key, agent_index) \
         VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(template)
    .bind(agent_name)
    .bind(random_key().await?)
    .bind(agent_index as i64)
    .execute(pool)
    .await
    .map_err(|error| error.to_string())?;
    Ok(if inserted.rows_affected() > 0 {
        Kept::Held
    } else {
        Kept::Taken
    })
}

pub async fn remove(template: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM antigravity_agents WHERE template = $1")
        .bind(template)
        .execute(pool().await?)
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub async fn set_conversation(
    template: &str,
    conversation_id: &str,
    workspace_path: Option<&str>,
) -> Result<bool, String> {
    let done = sqlx::query(
        "UPDATE antigravity_agents \
         SET conversation_id = $2, workspace_path = COALESCE($3, workspace_path) \
         WHERE template = $1",
    )
    .bind(template)
    .bind(conversation_id)
    .bind(workspace_path)
    .execute(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(done.rows_affected() > 0)
}

pub async fn clear_conversation(template: &str) -> Result<bool, String> {
    let done = sqlx::query(
        "UPDATE antigravity_agents SET conversation_id = NULL WHERE template = $1 AND conversation_id IS NOT NULL",
    )
    .bind(template)
    .execute(pool().await?)
    .await
    .map_err(|error| error.to_string())?;
    Ok(done.rows_affected() > 0)
}
