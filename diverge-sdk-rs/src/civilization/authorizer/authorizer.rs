//! Which authorizer.

use serde::{Deserialize, Serialize};

use crate::civilization::key::{self, exact};

/// What authorizes the requests of whoever names it: see the
/// [rules](super). Untagged JSON, one of four:
///
/// | form | is |
/// |------|----|
/// | `"admin"` | [`Admin`](Self::Admin) |
/// | `"none"` | [`None`](Self::None) |
/// | `{"template":…,"agent":{"template":…,"index":…}}` | [`Instance`](Self::Instance) |
/// | `{"template":…}` | [`Template`](Self::Template) |
///
/// An object with any other member does not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged)]
pub enum Authorizer {
    /// Everything is authorized, and nothing is asked: the string
    /// `"admin"`.
    Admin(Admin),
    /// Nothing is authorized, and nothing is asked: the string
    /// `"none"`.
    None(Nothing),
    /// A tool one agent owns: of a template whose image's `scope` is
    /// `instance`. It must exist already.
    Instance(Instance),
    /// The one tool of a template whose image's `scope` is `template`.
    /// It is made if there is none.
    Template(Template),
}

/// The string `"admin"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerAdmin")]
#[serde(rename_all = "snake_case")]
pub enum Admin {
    /// `"admin"`.
    Admin,
}

/// The string `"none"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerNone")]
#[serde(rename_all = "snake_case")]
pub enum Nothing {
    /// `"none"`.
    None,
}

/// A tool one agent owns, as an authorizer names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerInstance")]
#[serde(deny_unknown_fields)]
pub struct Instance {
    /// The tool template, by id.
    pub template: String,
    /// The agent that owns the tool, once and for all.
    pub agent: exact::Agent,
}

/// The one tool of a template, as an authorizer names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerTemplate")]
#[serde(deny_unknown_fields)]
pub struct Template {
    /// The tool template, by id.
    pub template: String,
}

impl Authorizer {
    /// The authorizer that authorizes everything.
    pub const ADMIN: Authorizer = Authorizer::Admin(Admin::Admin);

    /// The authorizer that authorizes nothing.
    pub const NONE: Authorizer = Authorizer::None(Nothing::None);

    /// The tool it is, once and for all; `None` for
    /// [`Admin`](Self::Admin) and [`None`](Self::None), which are no
    /// tool.
    pub fn tool(&self) -> Option<key::Tool> {
        match self {
            Authorizer::Admin(_) | Authorizer::None(_) => None,
            Authorizer::Instance(instance) => Some(key::Tool {
                template: instance.template.clone(),
                owner: key::Owner::Agent(key::Agent {
                    template: instance.agent.template.clone(),
                    index: instance.agent.index,
                    name: None,
                }),
            }),
            Authorizer::Template(template) => Some(key::Tool {
                template: template.template.clone(),
                owner: key::Owner::Template,
            }),
        }
    }
}
