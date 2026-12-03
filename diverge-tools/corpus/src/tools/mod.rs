//! The nine tools: two for entries, three for determinations, three for
//! the story ledger.

mod admit;
mod claim;
mod determination;
mod determine;
mod get;
mod revisions;
mod stories;
mod transition;
mod verify;

use std::sync::Arc;

use rmcp::model::{JsonObject, Tool};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::failure::Failure;
use crate::corpus::State;

/// Every tool's name, in the order they are listed.
pub const NAMES: [&str; 9] = [
    admit::NAME,
    get::NAME,
    revisions::NAME,
    determine::NAME,
    determination::NAME,
    verify::NAME,
    stories::NAME,
    transition::NAME,
    claim::NAME,
];

/// Every tool, as `tools/list` states them.
pub fn all() -> Vec<Tool> {
    vec![
        tool::<admit::Parameters>(admit::NAME, admit::DESCRIPTION),
        tool::<get::Parameters>(get::NAME, get::DESCRIPTION),
        tool::<revisions::Parameters>(revisions::NAME, revisions::DESCRIPTION),
        tool::<determine::Parameters>(determine::NAME, determine::DESCRIPTION),
        tool::<determination::Parameters>(determination::NAME, determination::DESCRIPTION),
        tool::<verify::Parameters>(verify::NAME, verify::DESCRIPTION),
        tool::<stories::Parameters>(stories::NAME, stories::DESCRIPTION),
        tool::<transition::Parameters>(transition::NAME, transition::DESCRIPTION),
        tool::<claim::Parameters>(claim::NAME, claim::DESCRIPTION),
    ]
}

/// Call the tool `name` with `arguments`, as the caller `who` the daemon
/// attested; its structured answer.
pub async fn call(name: &str, state: &State, arguments: JsonObject, who: &str) -> Result<Value, Failure> {
    match name {
        admit::NAME => admit::call(state, who, parameters(arguments)?).await,
        get::NAME => get::call(state, parameters(arguments)?).await,
        revisions::NAME => revisions::call(state, parameters(arguments)?).await,
        determine::NAME => determine::call(state, who, parameters(arguments)?).await,
        determination::NAME => determination::call(state, parameters(arguments)?).await,
        verify::NAME => verify::call(state, parameters(arguments)?).await,
        stories::NAME => stories::call(state, parameters(arguments)?).await,
        transition::NAME => transition::call(state, who, parameters(arguments)?).await,
        claim::NAME => claim::call(state, who, parameters(arguments)?).await,
        _ => Err(Failure::Parameters(format!("no tool named {name}"))),
    }
}

/// A tool, its input schema the JSON Schema of its parameters.
fn tool<P: JsonSchema>(name: &'static str, description: &'static str) -> Tool {
    let schema = serde_json::to_value(schemars::schema_for!(P)).ok().and_then(|value| value.as_object().cloned()).unwrap_or_default();
    Tool::new(name, description, Arc::new(schema))
}

/// The call's arguments, read as the tool's parameters.
fn parameters<P: DeserializeOwned>(arguments: JsonObject) -> Result<P, Failure> {
    serde_json::from_value(Value::Object(arguments)).map_err(|error| Failure::Parameters(error.to_string()))
}
