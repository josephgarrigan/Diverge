//! `verify`: walk every chain from genesis.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::corpus::State;
use crate::arguments::Arguments;
use crate::failure::Failure;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "verify";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Verify every chain: each entry's revisions and each determination's receipts are recomputed from \
genesis, not read from the head a row stores about itself. Answers `sound`, and every break with the row it was found at.";

/// What `verify` takes: nothing.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {}

/// Walk them.
pub async fn call(state: &State, _parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let breaks = store::entries::verify(pool).await?;
    Ok(json!({ "sound": breaks.is_empty(), "breaks": breaks }))
}
