//! What an agent is made from, less its name and what its
//! create adds.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::daemon::endpoints::agents::create::client::request::{FuseMount, Image, Provider};

/// Everything an agent is made from that is the same for
/// every one made from it, and that the image does not say for itself:
/// what it is for, the image, what it is given beyond what the image
/// needs, the arguments, the provider it runs on with the volumes it
/// mounts there, and its FUSE mounts.
/// What is not here is what differs one to the next — the name, and
/// what the
/// [agent's](crate::daemon::endpoints::agents::create) create
/// adds: a provider where the template names none, and mounts beside
/// the template's; and what the image says of itself, in its
/// [document](crate::shared::containers::info::Document): the memory
/// and the disk it needs. No template says any of those
/// again, so no two templates of one image disagree about the image.
///
/// # One shape, typed
///
/// `Type` is what the family says of itself, flat among the members:
/// [`AgentType`](crate::daemon::endpoints::agents::templates::AgentType),
/// which is `"type":"agent"` and nothing beside it, so an agent
/// template is `{"type":"agent",…}`. A tool template is not this
/// shape: it is a
/// [`dependencies::Template`](crate::shared::containers::dependencies::Template),
/// which carries no `type`, so the two hash apart however alike the
/// rest.
///
/// # The image's kind is the template's
///
/// An agent template's image is one whose document's `type` is
/// `agent`: an agent's create from a template of an image of the
/// other kind is that create's error.
///
/// # The provider and the mounts are the template's, and fixed
///
/// A template may name the one provider every container made from it
/// runs on, with the volumes of that provider each mounts, and FUSE
/// mounts of providers' volumes. They are inside the hash: the same
/// image pinned to two providers is two templates, and nothing of a
/// template changes after its create. A template that names no
/// provider leaves it to the agent's create, and to its
/// edit after; one that names a provider leaves no such choice. What
/// a create adds is added beside the template's, never in place of
/// it: the mounts a container has are the template's, in order, and
/// its own after them. Every volume a template names exists when the
/// template is made, the caller holding `mount` over it, and is held
/// by the template until the template is deleted: a delete of the
/// volume before then is refused. A template that names a provider, or a mount,
/// is one daemon's: a provider is named by how that daemon came to
/// know it. A template that names none travels, and hashes the same
/// anywhere.
///
/// Its id is its hash: see [`template`](super). What a caller may
/// not choose is not here at all rather than here and ignored: the
/// container's name, its ports, its entrypoint and its environment
/// are the provider's. What an agent may ask of the daemon is not here
/// either: its program declares it at its registration.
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
    /// nothing however large the image is. It does not govern the
    /// mounts: a volume is storage that already existed, with a size
    /// of its own.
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
    /// The one provider every container made from the template runs
    /// on, and the volumes of that provider each mounts. See
    /// [`Provider`]. Named only with at least one volume mount: a
    /// provider with none is the create's error.
    ///
    /// Absent, the template names none: the agent's
    /// create may name one, its edit may change it, and where neither
    /// does the daemon chooses a provider at each start. Present, it
    /// is every such container's for its life, and a create or an
    /// edit that names a provider of its own is refused. Absent from
    /// the template's JSON when absent here, so a template that names
    /// none hashes as it did before this member was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provider>,
    /// Files of providers' volumes served live across the daemon,
    /// mounted one each over FUSE into every container made from the
    /// template: see [`FuseMount`]. Before the create's own, in
    /// order. Absent from the JSON when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fuse_file_mounts: Vec<FuseMount>,
    /// Directories of providers' volumes served live across the
    /// daemon, mounted one each over FUSE into every container made
    /// from the template: see [`FuseMount`]. Before the create's own,
    /// in order. Absent from the JSON when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fuse_directory_mounts: Vec<FuseMount>,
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
