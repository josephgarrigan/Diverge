//! One tool template: what a civilization makes a tool from.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::civilization::authorizer::Authorizer;
use crate::civilization::expose::Expose;
use crate::shared::containers::request::Image;

/// One tool container, as a template: everything the civilization
/// needs to deploy it that the tool's image does not say for itself. A
/// [`create`](super::create) makes one, and an agent's template lists
/// it, or an attach names it, by its id.
///
/// A [`Container`](crate::shared::containers::request::Container) is an
/// image, two limits and arguments. The image and the
/// arguments are here, member for member. The limits are the image's
/// own — the `memory` and the `disk` of its
/// [document](crate::shared::containers::info::Document) — and what
/// this adds to each.
///
/// # What the image says, and this does not
///
/// The image is a tool's: its document's `type` is `tool`. No tool is
/// made from a template of an agent's image, and what would have made it
/// is refused. That document, and not this, says:
///
/// 1. How the tool is kept running, its
///    [`mode`](crate::shared::containers::info::Mode): lazy or eager.
/// 2. How far it is shared, its
///    [`scope`](crate::shared::containers::info::Scope): one per
///    agent, or one for all.
/// 3. The memory and the disk it needs.
///
/// So two agents that have a tool of one image have one kind of tool,
/// and no template says of an image what the image does not.
///
/// # Where it runs
///
/// A template names no provider: the civilization chooses one at each
/// start.
///
/// What the tool may ask of the civilization is its `authorizer`'s to
/// say, asked of every request the tool puts: see
/// [`authorizer`](crate::civilization::authorizer).
///
/// There is no name. A template is named by its ID: the lowercase
/// hexadecimal SHA-256 of its [`canonical`](crate::shared::canonical)
/// bytes — this template as compact JSON, absent members omitted, the
/// image's `references` absent too, every object key sorted at every
/// depth, the `arguments` included — sixty-four characters, computed over
/// [`hashed`](Self::hashed). The same
/// template under the same owner — the one agent, for an image whose
/// `scope` is `instance`, or nobody in particular, for one whose
/// `scope` is `template` — is the same tool, whichever way an agent
/// has it. The civilization merges
/// the tool's MCP tools into an agent's list under the name the tool's
/// own server gives itself, and the
/// program knows which tool serves each by the keys under `_meta`, see
/// [`shared::mcp`](crate::shared::mcp).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Template {
    /// The image: a digest and its references, as a
    /// `containers::tools::run` request names one. A tool's.
    pub image: Image,
    /// The memory the tool container has beyond what its image says it
    /// needs, in bytes. `0` gives it what the image needs and no more.
    /// The container's limit is the image's own `memory` and this,
    /// summed: a sum past 2 to the power 64 less 1 is refused where
    /// the tool would be made.
    pub extra_memory: u64,
    /// The bytes the tool container may write beyond what its image
    /// says it needs. `0` gives it what the image needs and no more.
    /// The container's limit is the image's own `disk` and this,
    /// summed, as [`extra_memory`](Self::extra_memory) is.
    pub extra_disk: u64,
    /// The arguments the tool container is registered with — the
    /// `arguments` of the run request that makes it, verbatim.
    pub arguments: Value,
    /// What authorizes every request a container of this template puts to
    /// the civilization: see [`authorizer`](crate::civilization::authorizer).
    /// Required, and part of the id: it never changes.
    pub authorizer: Authorizer,
    /// What of the tool is reached at a public URL: see
    /// [`expose`](crate::civilization::expose). Of an image of any mode and
    /// scope, though one whose scope is `instance` has no `path` named,
    /// and only of a door the image's document states.
    /// Open for as long as the tool is there to expose. Absent
    /// when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expose: Vec<Expose>,
}

impl Template {
    /// The template as its id hashes it: the same, with the image's
    /// references absent, since where the bytes may be fetched is not
    /// what the tool is.
    pub fn hashed(&self) -> Template {
        Template {
            image: self.image.hashed(),
            ..self.clone()
        }
    }
}
