//! `stories`: the queue's first question — which stories stand where.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;
use crate::store::stories::List;

/// The tool's name.
pub const NAME: &str = "stories";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "List the stories this corpus holds, with the state each stands in now: filter by state, project, \
ward or lane, newest state first, and pass `cursor` back to read the next page. State is the determination's head, or \
`proposed` where a story has never been transitioned; it is never a field the entry copies.";

/// What `stories` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The state to keep: `proposed`, `ready`, `assigned`, `running`,
    /// `review`, `merged`, `audited`, `blocked`, `superseded`, `dead`.
    #[serde(default)]
    pub state: Option<String>,
    /// Keep the stories whose frontmatter names this project.
    #[serde(default)]
    pub project: Option<String>,
    /// Keep the stories whose frontmatter names this ward.
    #[serde(default)]
    pub ward: Option<String>,
    /// Keep the stories whose frontmatter names this lane.
    #[serde(default)]
    pub lane: Option<String>,
    /// At most this many. Absent, 50; more than 200 is 200.
    #[serde(default)]
    pub limit: Option<i64>,
    /// The `next` of a previous answer, for the page after it.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Read the page.
pub async fn call(state: &State, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let (stories, next) = store::stories::list(
        pool,
        &arguments.domain,
        &List {
            state: parameters.state,
            project: parameters.project,
            ward: parameters.ward,
            lane: parameters.lane,
            limit: parameters.limit.unwrap_or(50),
            cursor: parameters.cursor,
        },
    )
    .await?;
    Ok(json!({ "stories": stories, "next": next }))
}
