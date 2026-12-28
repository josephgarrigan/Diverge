//! The members an agent's create names beside its name.

use serde::{Deserialize, Serialize};

/// Everything a create names beside the name: the template. No account
/// and no provider is among them: no container holds the one, and the
/// civilization chooses the other at each start. Flattened into an
/// [agent's](crate::civilization::endpoints::agents::create) create, so its
/// members are the request's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Inner {
    /// The template the container is made from, by its id — the hash
    /// an agents `templates::create` answered. An id no agent template
    /// of the caller's has is the create's
    /// error. Everything the template says is the container's for its
    /// life.
    pub template: String,
}
