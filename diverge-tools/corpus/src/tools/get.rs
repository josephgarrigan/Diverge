//! `get`: the entry at its head.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::arguments::Arguments;
use crate::failure::Failure;
use crate::corpus::State;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "get";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Read an entry at its head: the revision it stands at, its body and frontmatter, its hash, and \
who admitted that revision and when.";

/// What `get` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The entry's urn.
    pub urn: String,
}

/// Read it.
pub async fn call(state: &State, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let entry = store::entries::entry(pool, &parameters.urn).await?;
    Ok(serde_json::to_value(entry).expect("an entry is JSON"))
}
