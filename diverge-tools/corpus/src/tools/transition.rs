//! `transition`: move a story by an action its state allows.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "transition";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Apply one action to a story: `Mark Ready`, `Assign`, `Start`, `Submit for Review`, `Approve`, \
`Audit`, `Block`, `Re-propose`, `Supersede`, `Requeue`, `Dead-letter`. The door is the corpus's table, so an action the \
state does not allow is refused; the role it takes is the corpus's arguments, so a caller without it is refused; and \
every move is a receipt, never an edit.";

/// What `transition` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The story's urn: `urn:tm:task:sm-101`.
    pub urn: String,
    /// The action, as the machine spells it.
    pub action: String,
    /// Why, where the action deserves a reason — `Dead-letter`, `Block`.
    #[serde(default)]
    pub reason: Option<String>,
}

/// Move it, under the caller's name.
pub async fn call(state: &State, who: &str, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    if parameters.action.trim().is_empty() {
        return Err(Failure::Parameters("the action is empty: a transition is an act, and it is named".to_string()));
    }
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let applied = store::stories::transition(pool, arguments, &parameters.urn, &parameters.action, who, parameters.reason.as_deref()).await?;
    Ok(serde_json::to_value(applied).expect("an applied transition is JSON"))
}
