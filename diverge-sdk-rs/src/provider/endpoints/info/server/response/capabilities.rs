//! What a provider does, of everything this specification lets a
//! provider do.

use serde::{Deserialize, Serialize};

use super::{ContainersCapabilities, ImagesCapabilities};

/// Which of the specification's optional parts this provider serves.
///
/// Every provider serves every endpoint's wire — it reads every
/// request and answers it — but not every provider does everything a
/// request may ask: one runs no containers, one has no Store,
/// one pulls from no registry.
/// Each such part is one member here, and a request past it is not
/// a failure but a refusal the endpoint has a variant of its own for,
/// named below member by member. A caller that read these composes
/// no such request; one that did not reads the refusal.
///
/// # Flat, and tolerant
///
/// One object, every member at the top: `containers`, whose object names the
/// platforms run and says which of a container's usage is measured; `images`, whose object says whether there is a
/// Store and which registries are pulled from; and `expose`, a boolean. A member absent is the capability
/// absent — `false`, the empty list, no object — so a provider states only what it does. A member a
/// reader does not know is ignored: see [`Frame`](super::Frame).
///
/// # What is not here
///
/// Every quantity — how many containers, how much disk — which is a limit, not a
/// capability, and answered where it binds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Capabilities {
    /// The provider runs containers, and for which platforms: it
    /// answers
    /// [`containers::agents::run`](crate::provider::endpoints::containers::agents::run)
    /// and
    /// [`containers::tools::run`](crate::provider::endpoints::containers::tools::run).
    /// See [`ContainersCapabilities`]. Absent — no object — each
    /// answers `Unsupported`, the first and only response of its
    /// scope, and nothing is fetched and nothing is deployed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub containers: Option<ContainersCapabilities>,
    /// What the provider does with images: whether it keeps a Store,
    /// and the registries it pulls from. See
    /// [`ImagesCapabilities`]. Absent — the object of no member — it
    /// keeps no Store and pulls from no registry.
    #[serde(default)]
    pub images: ImagesCapabilities,
    /// The provider exposes: it accepts HTTP requests at URLs of its
    /// own and forwards each to what a connected identity exposed
    /// there, and it answers
    /// [`expose::url`](crate::provider::endpoints::expose::url) and
    /// [`expose::run`](crate::provider::endpoints::expose::run).
    /// `false`, it exposes nothing, and each of the two answers
    /// `Unsupported`, the first and only response of its scope.
    /// Absent, `false`.
    #[serde(default)]
    pub expose: bool,
}
