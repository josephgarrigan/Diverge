//! One tool template: what an agent's program declares as a
//! dependency, and what a civilization makes a tool from.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::request::Image;
use crate::civilization::expose::Expose;

/// One tool container, as a template: everything the
/// caller needs to deploy it that the tool's image does not say for
/// itself, as fields and not as words. An agent's program declares one
/// for each tool it depends on, and it is the civilization's tool template —
/// what a
/// [`tools::templates::create`](crate::civilization::endpoints::tools::templates::create)
/// makes and an agent's record lists by id — one shape and one id
/// either way. A tool container depends on nothing.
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
/// The image is a tool's: its document's `type` is `tool`. A
/// declaration of an agent's image is the registration's error, and a
/// listing of one on an agent's record is the attach's. That document,
/// and not this, says:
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
/// A template names no provider: the caller chooses one at each start.
///
/// What the tool may ask of the caller is not here: the tool's own
/// program declares it at its registration, every time it starts — see
/// the `permissions` of the
/// [`register`](crate::container_proxy::inside::register) answer.
///
/// There are no instructions: everything the caller deploys is a
/// field, and the caller needs no prose to choose it.
///
/// There is no name. A template is named by its ID: the lowercase
/// hexadecimal SHA-256 of its [`canonical`](crate::shared::canonical)
/// bytes — this template as compact JSON, absent members omitted, the
/// image's `references` absent too, every object key sorted at every
/// depth, the `arguments` included — sixty-four characters, which the caller computes over
/// [`hashed`](Self::hashed). Two declarations with one id are one
/// dependency, and a list that declares one twice is refused; the same
/// template under the same owner — the one agent, for an image whose
/// `scope` is `instance`, or nobody in particular, for one whose
/// `scope` is `template` — is the same tool, whichever way an agent
/// has it. The caller merges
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
    /// an agent comes to have the tool — the registration's error, or
    /// the edit's.
    pub extra_memory: u64,
    /// The bytes the tool container may write beyond what its image
    /// says it needs. `0` gives it what the image needs and no more.
    /// The container's limit is the image's own `disk` and this,
    /// summed, as [`extra_memory`](Self::extra_memory) is.
    pub extra_disk: u64,
    /// The arguments the tool container is registered with — the
    /// `arguments` of the run request that makes it, verbatim.
    pub arguments: Value,
    /// What of the tool is reached at a public URL: see
    /// [`expose`](crate::civilization::expose). Of an image of any mode and
    /// scope, though one whose scope is `instance` has no `path` named.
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
