//! What an agent is made from, less its name.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::civilization::authorizer::Authorizer;
use crate::civilization::endpoints::agents::create::client::request::Image;

/// Everything an agent is made from that is the same for
/// every one made from it, and that the image does not say for itself:
/// what it is for, the image, what it is given beyond what the image
/// needs, the arguments, and the tools it has for as long as it is.
/// What is not here is what differs one to the next — the name; and
/// what the image says of itself, in its
/// [document](crate::shared::containers::info::Document): the memory
/// and the disk it needs. No template says any of those
/// again, so no two templates of one image disagree about the image.
///
/// # One shape, typed
///
/// `Type` is what the family says of itself, flat among the members:
/// [`AgentType`](crate::civilization::endpoints::agents::templates::AgentType),
/// which is `"type":"agent"` and nothing beside it, so an agent
/// template is `{"type":"agent",…}`. A tool template is not this
/// shape: it is a
/// [`Template`](crate::civilization::endpoints::tools::templates::Template)
/// of its own, which carries no `type`, so the two hash apart however alike the
/// rest.
///
/// # The image's kind is the template's
///
/// An agent template's image is one whose document's `type` is
/// `agent`: an agent's create from a template of an image of the
/// other kind is that create's error.
///
/// # Fixed, and anywhere's
///
/// Nothing of a template changes after its create. It names no
/// provider — the civilization chooses one at each start of what is made
/// from it — so it hashes the same anywhere.
///
/// Its id is its hash: see [`template`](super). What a caller may
/// not choose is not here at all rather than here and ignored: the
/// container's name, its ports, its entrypoint and its environment
/// are the provider's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Template<Type> {
    /// What the family says of itself, flat among the members: its
    /// `type`, `agent`. Inside the hash.
    #[serde(flatten)]
    pub r#type: Type,
    /// The image: a digest and its references. See [`Image`]; the id
    /// hashes it with the references absent, see [`hashed`](Self::hashed).
    pub image: Image,
    /// How much memory the container has beyond what its image says
    /// it needs, in BYTES. `0` gives it what the image needs and no
    /// more.
    ///
    /// The container's limit is the image's own
    /// [`memory`](crate::shared::containers::info::Document::memory)
    /// and this, summed: a sum past 2 to the power 64 less 1 is the
    /// create's error. The limit is a ceiling, not a hint. A process
    /// that exceeds what the container is allowed is killed by the
    /// kernel rather than told — no failed allocation to catch, no
    /// warning first — and the container will not see the number in
    /// its own `/proc/meminfo`, which reports the host's. An image
    /// that sizes itself off what it thinks it has will size itself
    /// wrong.
    ///
    /// Bytes rather than megabytes because a unit that has to be
    /// spelled out in prose is a unit half of everyone gets wrong.
    pub extra_memory: u64,
    /// How much the container may WRITE beyond what its image says it
    /// needs, in BYTES. `0` gives it what the image needs and no more.
    ///
    /// The container's limit is the image's own
    /// [`disk`](crate::shared::containers::info::Document::disk) and
    /// this, summed, as [`extra_memory`](Self::extra_memory) is. The
    /// limit is on the container's own filesystem only — what it adds
    /// to or changes over the image it came from. The image's layers
    /// are read-only and are not counted, so a container starts at
    /// nothing however large the image is.
    ///
    /// Bytes rather than megabytes, for the reason
    /// [`extra_memory`](Self::extra_memory) gives.
    pub extra_disk: u64,
    /// What the image is told once, as the image defines it, for the
    /// container's life.
    ///
    /// A JSON value, because this crate does not know what an image
    /// takes — a model, tools, a tool server's own knobs — and a wire
    /// that typed it would have to be revised for every image that ever
    /// ran. It is handed to the container and not read here.
    pub arguments: Value,
    /// What authorizes every request a container of this template puts to
    /// the civilization: see [`authorizer`](crate::civilization::authorizer).
    /// Required, and part of the id: it never changes.
    pub authorizer: Authorizer,
    /// The tools every agent of this template has, by the ids of their
    /// tool templates, in the order the agent is served them. Part of the
    /// id, the order included. The rules:
    ///
    /// 1. **Each is a tool template the civilization has**, or the
    ///    template is not made: the create answers `ToolTemplateNotFound`.
    ///    One listed twice is the create's error. Nothing else is asked
    ///    of them here.
    /// 2. **An agent has them from its create**, which finds or makes
    ///    each, and is refused where one may not be made.
    /// 3. **None is ever taken from an agent**: a
    ///    [`detach`](crate::civilization::endpoints::agents::detach) of
    ///    one is refused, and so is an
    ///    [`attach`](crate::civilization::endpoints::agents::attach). What
    ///    an agent has beside these is attached.
    /// 4. **A tool template listed here is not deleted** while this
    ///    template is.
    ///
    /// Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<String>,
}

impl<Type: Clone> Template<Type> {
    /// The template as its id hashes it: the same, with the image's
    /// references absent, since where the bytes may be fetched is not
    /// what the template is.
    pub fn hashed(&self) -> Template<Type> {
        Template {
            image: self.image.hashed(),
            ..self.clone()
        }
    }
}
