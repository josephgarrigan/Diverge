//! `verify`: walk every chain from genesis.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::corpus::State;
use crate::failure::Failure;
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
    let pool = state.store.pool(&state.client).await?;
    let breaks = store::entries::verify(pool).await?;
    Ok(json!({ "sound": breaks.is_empty(), "breaks": breaks }))
}
