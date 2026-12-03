//! `admit`: append a revision of an entry.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;

/// The tool's name.
pub const NAME: &str = "admit";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Admit an entry: the body becomes the entry's next revision, and the answer says where it \
now stands. Bytes that are the head's already append nothing and answer `unchanged: true`. Who admitted it is the \
caller the daemon attested, never an argument.";

/// What `admit` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// The entry's urn: `urn:kb:research:note-01`.
    pub urn: String,
    /// What the entry says, in this revision.
    pub body: String,
    /// The entry's frontmatter, as kept beside the body. Absent, `{}`.
    #[serde(default)]
    pub frontmatter: Value,
}

/// Admit the revision, if this caller may write.
pub async fn call(state: &State, who: &str, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    if !arguments.may_admit(who) {
        return Err(Failure::Forbidden(format!("{who} may read this corpus but not admit into it: the corpus names who may")));
    }
    let frontmatter = match parameters.frontmatter {
        Value::Object(_) => parameters.frontmatter,
        Value::Null => json!({}),
        _ => return Err(Failure::Parameters("the frontmatter is an object".to_string())),
    };
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let admitted = store::entries::admit(pool, &arguments.domain, &arguments.collection, &parameters.urn, &parameters.body, &frontmatter, who).await?;
    Ok(json!({
        "urn": admitted.urn,
        "seq": admitted.seq,
        "hash": admitted.hash,
        "unchanged": admitted.unchanged,
    }))
}
