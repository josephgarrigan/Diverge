//! `claim`: take a ready story, one claimant.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;
use crate::store::stories::LEASE_SECONDS;

/// The tool's name.
pub const NAME: &str = "claim";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Take a ready story: the head of the queue, or the urn named. One claimant wins — the row is \
locked, so a second claim is refused and told who holds it and until when. The claim is a receipt carrying who holds it \
and its lease. Only a `ready` story is claimed, and nothing here requeues on its own: a lease that has passed is the \
conductor's signal to `transition` it with `Requeue`, which counts against the cycle cap.";

/// What `claim` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The story to claim. Absent, the head of the ready queue.
    #[serde(default)]
    pub urn: Option<String>,
    /// How long the claim holds, in seconds: at most a day. Absent, 45
    /// minutes.
    #[serde(default)]
    pub lease_seconds: Option<i64>,
}

/// Claim it, under the caller's name.
pub async fn call(state: &State, who: &str, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let lease = parameters.lease_seconds.unwrap_or(LEASE_SECONDS);
    if !(1..=86_400).contains(&lease) {
        return Err(Failure::Parameters(format!("a lease of {lease} seconds is not one: it is at least 1 and at most 86400")));
    }
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let claimed = store::stories::claim(pool, arguments, parameters.urn.as_deref(), lease, who).await?;
    Ok(json!({ "claim": claimed }))
}
