//! What an agent template says of itself beside what every template
//! says: that it is one.

use serde::{Deserialize, Serialize};

/// `"type":"agent"`, and nothing beside it: what tells an agent
/// template from a tool template with the same image, limits and
/// arguments. Flat among the template's members: a template whose
/// `type` is anything else does not decode as an agent template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "type", rename = "agent")]
pub struct AgentType {}

/// An agent template: the civilization's one
/// [`Template`](crate::civilization::template::Template), typed
/// [`AgentType`].
pub type Template = crate::civilization::template::Template<AgentType>;

/// An agent template as a get or a list answers it: the civilization's one
/// [`Shown`](crate::civilization::template::Shown), typed [`AgentType`].
pub type Shown = crate::civilization::template::Shown<AgentType>;
