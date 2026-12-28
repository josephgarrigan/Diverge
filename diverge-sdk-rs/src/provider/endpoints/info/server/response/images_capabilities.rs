//! What a provider does with images.

use serde::{Deserialize, Serialize};

/// What a provider does with images: whether it keeps a Store,
/// and the registries it pulls from. A member absent
/// is that part absent, so a provider that does nothing with images
/// sends no object, or an empty one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct ImagesCapabilities {
    /// The provider keeps the Store for its callers. `true`, the
    /// provider answers
    /// [`images::list`](crate::provider::endpoints::images::list),
    /// [`push`](crate::provider::endpoints::images::push),
    /// [`merge`](crate::provider::endpoints::images::merge),
    /// [`publish`](crate::provider::endpoints::images::publish) and
    /// [`delete`](crate::provider::endpoints::images::delete), and
    /// [`images::read`](crate::provider::endpoints::images::read) looks
    /// in it first. `false`, each of the five answers `Unsupported`,
    /// and `read` answers `Unsupported` when
    /// [`registries`](ImagesCapabilities::registries) is empty as
    /// well. Absent, `false`.
    #[serde(default)]
    pub store: bool,
    /// The registries the provider pulls from: each a host as a
    /// [`Reference`](crate::shared::containers::request::Reference)
    /// names it — `docker.io`, `ghcr.io`, `registry.example.com:5000`
    /// — and the whole of them. An
    /// [`images::read`](crate::provider::endpoints::images::read)
    /// consults exactly these after the caller's Store, and a reference
    /// naming any other is ignored; a run's image whose references
    /// name none of these, and that neither the caller's Store nor the
    /// caller holds, cannot be supplied. Absent — empty — the provider
    /// pulls from no registry, and `read` answers `Unsupported` when
    /// [`store`](ImagesCapabilities::store) is `false` as well.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub registries: Vec<String>,
}
