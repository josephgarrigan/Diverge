//! Who names a tool their authorizer.

use serde::{Deserialize, Serialize};

use crate::shared::Identity;

/// Everything that names a tool its [`Authorizer`](super::Authorizer), as
/// a delete refused because of it answers: each in the order it came to
/// name it, each list absent when empty.
///
/// The tool is let go when each account is deleted or edited to name
/// another, and each template is deleted.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Named {
    /// The accounts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<Identity>,
    /// The agent templates, by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_templates: Vec<String>,
    /// The tool templates, by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_templates: Vec<String>,
}

impl Named {
    /// Whether nothing names it.
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty() && self.agent_templates.is_empty() && self.tool_templates.is_empty()
    }
}
