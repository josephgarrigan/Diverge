//! How far a dependency tool is shared.

use serde::{Deserialize, Serialize};

/// What a dependency tool is one of: one per parent agent, or one per
/// dependency tool template, for every agent that declares it,
/// whatever agent template they are made from. A [`Tool`](super::Tool)'s document states
/// one, and no declaration says another: how far a tool is shared is
/// what its program is built for. It is read where the image is
/// declared as a dependency, and not where it is made into a
/// standalone tool, which is one container of its own. An agent's
/// document has none.
///
/// The scope names the tool: the same declaration under the same
/// scope key is the same tool, joined and not made again. It does not
/// name what the tool's compartments are — those are of the same
/// three scopes for every container, see
/// [`Scope`](crate::container_proxy::inside::Scope) — but for
/// one thing: a template-scoped tool runs for no one agent, and so has no
/// `instance` compartment. Snake case on the wire: `"instance"`,
/// `"template"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// One tool per parent agent: the tool deployed for one agent is
    /// its own, and two agents' tools of this image are two
    /// containers. The one scope under which a lazy tool mounts the
    /// agent's files.
    Instance,
    /// One tool per dependency tool template: every agent that
    /// declares that template, from whatever agent template, is
    /// attached to the one tool.
    Template,
}
