//! `determination`: what may happen now, and every receipt that says so.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "determination";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Read a determination at its head, with every receipt oldest first: each answer, its basis, who \
approved it and when, and the hash that links it to the receipt before it. An allow whose clock has passed lapses here, \
and the lapse is a receipt like any other.";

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
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let determination = store::entries::determination(pool, &arguments.domain, &parameters.subject, &parameters.kind).await?;
    Ok(serde_json::to_value(determination).expect("a determination is JSON"))
}
