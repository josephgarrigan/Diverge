//! Asking for a container.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Image, Which};

/// Ask a provider to create a container.
///
/// Everything here is what a caller may CHOOSE, and it is the same for
/// every kind of container — the arguments included, which either
/// kind is handed once: what differs between an agent and a tool
/// server is what a caller says into it once it runs, on a channel,
/// not here.
/// What a caller may not choose is not here at all rather than here
/// and ignored — the container's name, its published ports, its
/// entrypoint and its environment are the provider's, because they
/// are how the provider reaches the container and how the container
/// reaches back. There is no environment: the arguments are the
/// caller's only provisioning channel, and a field that is accepted
/// and ignored is a field callers will believe in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Container {
    /// The image: a digest and its references. See [`Image`]. The
    /// provider hands it to the container beside the arguments and
    /// the template, at its registration, verbatim: it is the
    /// program's to know which image it runs as.
    pub image: Image,
    /// The template the container is made from, by id: the caller's
    /// word for what this container is an instance of — an agent
    /// template's id or a tool template's, each the lowercase
    /// hexadecimal SHA-256 of the
    /// template's canonical bytes. The provider hands it to the
    /// container beside the arguments, at its registration, and reads
    /// nothing of it: it is the program's to know which template it
    /// runs as.
    pub template: String,
    /// Which record of that template the container is: an agent's
    /// `index`, or a tool's `owner`,
    /// flat beside `template`. See [`Which`]. The provider hands it to
    /// the container beside the template, at its registration, and
    /// reads nothing of it: it is the program's to know which record
    /// it runs as.
    #[serde(flatten)]
    pub which: Which,
    /// How much memory the container may have, in BYTES.
    ///
    /// A ceiling, not a hint. A process that exceeds what the
    /// container is allowed is killed by the kernel rather than told —
    /// no failed allocation to catch, no warning first — and the
    /// container will not see this number in its own
    /// `/proc/meminfo`, which reports the host's. An image that sizes
    /// itself off what it thinks it has will size itself wrong.
    ///
    /// Bytes rather than megabytes because a unit that has to be
    /// spelled out in prose is a unit half of everyone gets wrong.
    pub memory: u64,
    /// How much the container may WRITE, in BYTES.
    ///
    /// Its own filesystem only — what it adds to or changes over the
    /// image it came from. The image's layers are read-only and are
    /// not counted, so a container starts at nothing however large the
    /// image is.
    ///
    /// Bytes rather than megabytes, for the reason
    /// [`memory`](Self::memory) gives.
    pub disk: u64,
    /// What the image is told once, as the image defines it, for the
    /// container's life.
    ///
    /// A JSON value, because this crate does not know what an image
    /// takes — an agent's model and tools, a tool server's own knobs
    /// — and a wire that typed it would have to be revised for every
    /// image that ever ran. The provider hands it to the container
    /// and does not read it; what the value MAY be is what the image's
    /// [`info`](crate::shared::containers::info) answers — its
    /// DIVERGE.md — for either kind of container.
    pub arguments: Value,
}
