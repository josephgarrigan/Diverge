//! The members an agent's create names beside its name.

use serde::{Deserialize, Serialize};

use crate::daemon::agent_log::Identity;
use crate::daemon::endpoints::agents::create::client::request::{FuseMount, VolumeMount};

/// Everything a create names beside the name: the template, and what
/// the container has beyond its template — a provider where the
/// template names none, volume mounts on the provider in effect, and
/// FUSE mounts. No account is among them: no container holds one.
/// Flattened into an
/// [agent's](crate::daemon::endpoints::agents::create) create, so its
/// members are the request's own.
///
/// # Beside the template's, never in its place
///
/// A [template](crate::daemon::template::Template) may name a provider
/// with volume mounts, and FUSE mounts. Those are every container's
/// made from it, and no create or edit changes them. What is named
/// here is the container's own, in addition:
///
/// - The provider in effect is the template's where it names one, this
///   one's where the template names none, and otherwise none: the
///   daemon chooses a provider at each start.
/// - The mounts in effect are the template's, in order, and these
///   after them, list by list.
/// - A [`provider`](Self::provider) here, the template naming one, is
///   the create's error.
/// - A [`volume_mounts`](Self::volume_mounts) entry here, with no
///   provider in effect, is the create's error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Inner {
    /// The template the container is made from, by its id — the hash
    /// an agents `templates::create` answered. An id no agent template
    /// of the caller's has is the create's
    /// error. Everything the template says is the container's for its
    /// life.
    pub template: String,
    /// The one provider the container runs on, where its template
    /// names none: by its [`Identity`], as the daemon knows it. A
    /// provider the daemon does not accept by that identity is the
    /// create's error; so is this member present where the template
    /// names a provider.
    ///
    /// Absent, and the template naming none, the container runs on
    /// whichever provider the daemon chooses, and mounts no volume: a
    /// volume is a provider's own and does not carry across. An edit
    /// may set it, change it or take it away while the container is
    /// not running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Identity>,
    /// Volumes of the provider in effect, made visible inside the
    /// container, after the template's own: see [`VolumeMount`].
    /// Ordered, and applied in order. The `volume_name` is a name in
    /// the daemon's listing from that provider. With no provider in
    /// effect, an entry is the create's error.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub volume_mounts: Vec<VolumeMount>,
    /// Files of providers' volumes served LIVE across the daemon,
    /// mounted one each over FUSE, after the template's own.
    ///
    /// Each names a file by a provider, a volume of that provider's
    /// and a path in it, and its path in the container — see
    /// [`FuseMount`]; each may name a different provider. Every one
    /// is mounted before the container runs, and every read and every
    /// write of a piece inside the container is one ask, forwarded by
    /// the daemon to the volume's provider and served from the
    /// volume's file in place. The file is
    /// overwritten in place only; a program that replaces its file by
    /// rename needs a directory mount. Its container path is no other
    /// mount's, and lies inside none, as every mount's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fuse_file_mounts: Vec<FuseMount>,
    /// Directories of providers' volumes served LIVE across the
    /// daemon, mounted one each over FUSE, after the template's own.
    ///
    /// Each names a directory by a provider, a volume of that
    /// provider's and a path in it, and its path in the container —
    /// see [`FuseMount`]; each may name a different provider. The
    /// whole tree under the volume path is what the container sees:
    /// every listing, stat, read or write of a piece, truncation,
    /// change of attributes, creation, removal and rename inside the
    /// container is one ask, forwarded by the daemon to the volume's
    /// provider and served from the volume's tree in place. No other
    /// mount may lie inside it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fuse_directory_mounts: Vec<FuseMount>,
}
