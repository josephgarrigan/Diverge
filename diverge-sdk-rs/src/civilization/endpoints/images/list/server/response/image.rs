//! One image in a Store of the civilization's, as its provider lists it.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::containers::request::Reference;

use crate::civilization::agent_log::Identity;
use crate::shared::listing::Keyed;

/// One image the civilization owns: the provider whose Store it is in, and
/// what that provider's listing says of it — its digest, its size, and
/// when the civilization came to own it. No creator and
/// no tags: an image is no record of the civilization's, and the Store on a
/// provider is the civilization's own, whichever account built or pushed
/// into it.
///
/// The digest is what a template's image names: a container the
/// civilization runs on that provider naming it runs it from the Store,
/// with nothing pulled and nobody asked.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Image {
    /// The provider whose Store of the civilization's holds it: see
    /// [`Identity`].
    pub provider: Identity,
    /// The manifest digest of the image as the provider holds it,
    /// `<algorithm>:<hex>`: the whole of how it is named, with the
    /// provider.
    pub digest: String,
    /// Its size in BYTES: every blob it reaches and its manifests, as
    /// the provider counts them against the Store's capacity.
    pub bytes: u64,
    /// When the civilization came to own it — the build or the push ended —
    /// as the provider says: its listing's seconds since the Unix
    /// epoch, as an RFC 3339 timestamp in UTC.
    pub created: DateTime<Utc>,
    /// The platforms the image's manifest names, each a
    /// [platform string](crate::shared::platform::of), in the
    /// manifest's order: what the digest is for.
    pub manifest_platforms: Vec<String>,
    /// The platforms the civilization holds of it on the provider: those of
    /// `manifest_platforms` a build or a push brought in. Equal to it,
    /// the image is whole; fewer, a push adds the rest.
    pub platforms: Vec<String>,
    /// Where it was published from that provider: each a registry and
    /// a repository path there. Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<Reference>,
}

/// Keyed by the provider and the digest: one image is one digest,
/// owned once on a provider.
impl Keyed for Image {
    type Key = (Identity, String);

    fn key(&self) -> (Identity, String) {
        (self.provider.clone(), self.digest.clone())
    }
}
