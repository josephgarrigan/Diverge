//! `revisions`: the entry's history, newest first.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::arguments::Arguments;
use crate::failure::Failure;
use crate::corpus::State;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "revisions";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "List an entry's revisions, newest first: each one's seq, its hash, the hash it links to, who \
admitted it and when. The bodies are `get`'s, one revision at a time.";

/// What `revisions` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The entry's urn.
    pub urn: String,
    /// How many to answer, at most. Absent, 20; more than 200 is 200.
    #[serde(default = "default_limit")]
    pub limit: i64,
}

/// The limit unless the caller asked for one.
fn default_limit() -> i64 {
    20
}

/// List them.
pub async fn call(state: &State, parameters: Parameters) -> Result<Value, Failure> {
    let limit = parameters.limit.clamp(1, 200);
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let revisions: Vec<store::entries::Revision> = store::entries::revisions(pool, &parameters.urn, limit).await?;
    Ok(serde_json::json!({ "urn": parameters.urn, "revisions": revisions }))
}
