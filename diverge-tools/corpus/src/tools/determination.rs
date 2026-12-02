//! `determination`: what may happen now, and every receipt that says so.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::failure::Failure;
use crate::corpus::State;
use crate::store;

/// The tool's name.
pub const NAME: &str = "determination";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Read a determination at its head, with every receipt oldest first: each answer, its basis, who \
approved it and when, and the hash that links it to the receipt before it.";

/// What `determination` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// What the determination is about.
    pub subject: String,
    /// Which question it answers.
    pub kind: String,
}

/// Read it.
pub async fn call(state: &State, parameters: Parameters) -> Result<Value, Failure> {
    let pool = state.store.pool(&state.client).await?;
    let determination = store::entries::determination(pool, &parameters.subject, &parameters.kind).await?;
    Ok(serde_json::to_value(determination).expect("a determination is JSON"))
}
