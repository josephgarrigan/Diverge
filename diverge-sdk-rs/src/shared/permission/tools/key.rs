//! One tool, as a grant lists it.

use serde::{Deserialize, Serialize};

use crate::shared::permission::agents;

/// One tool a grant reaches, by what names it once and for
/// all on the daemon that holds it: the tool template it is made
/// from, and whose it is. One JSON object,
/// `{"template":…,"owner":…}`. No other member decodes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ToolKey")]
#[serde(deny_unknown_fields)]
pub struct Key {
    /// The tool template, by id.
    pub template: String,
    /// Whose the tool is: see [`Owner`].
    pub owner: Owner,
}

/// Whose a listed tool is: the one agent it is for, or
/// nobody in particular. Externally tagged on the wire, snake case:
/// `{"agent":{"template":…,"index":…}}`, or the string `"template"`. An
/// agent is named by its template and index and never by its name,
/// which may be given again. A tool another daemon runs has no form
/// here: no list names one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ToolKeyOwner")]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    /// The one agent, once and for all: a tool's whose
    /// template's image's `scope` is `instance`.
    Agent(agents::Key),
    /// Nobody in particular: a tool's whose template's image's
    /// `scope` is `template`.
    Template,
}
