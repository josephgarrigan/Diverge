//! How far a tool is shared.

use serde::{Deserialize, Serialize};

/// What a tool is one of: one per agent that has it, or one per
/// tool template, for every agent that has it,
/// whatever agent template they are made from. A [`Tool`](super::Tool)'s document states
/// one, and no template says another: how far a tool is shared is
/// what its program is built for. It is read wherever a tool is made
/// from the image: where an agent's program declares a template of
/// it, and where an agent's record lists one. An agent's
/// document has none.
///
/// The scope names the tool: the same template under the same
/// owner — the one agent, or nobody in particular — is the same tool,
/// joined and not made again. It does not
/// name what the tool's compartments are — those are of the same
/// three scopes for every container, see
/// [`Scope`](crate::container_proxy::inside::Scope) — but for
/// one thing: a tool of the `template` scope runs for no one agent, and so has no
/// `instance` compartment. Snake case on the wire: `"instance"`,
/// `"template"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// One tool per agent: the tool deployed for one agent is
    /// its own, and two agents' tools of this image are two
    /// containers. The one scope under which a lazy tool mounts the
    /// agent's files.
    Instance,
    /// One tool per tool template: every agent that
    /// has a tool of that template, from whatever agent template,
    /// has the one tool.
    Template,
}
