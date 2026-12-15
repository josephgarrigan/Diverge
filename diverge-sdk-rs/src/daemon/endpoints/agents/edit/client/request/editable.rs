//! The agent as a patch sees it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::daemon::agent_log::Identity;
use super::Listing;
use crate::daemon::endpoints::agents::create::client::request::{FuseMount, VolumeMount};

/// The members of an agent an edit may change, as one JSON document:
/// what a patch is applied to, and what its result must be again —
/// every member present, a member the patch takes away read as
/// absent or empty, and no member this type does not have.
///
/// # The agent's own, and nothing of its template
///
/// Every member here is what the agent's create named beside its
/// template, as [`Inner`](crate::daemon::create::Inner) states it.
/// The template's provider and the template's mounts are not in this
/// document, and no patch reaches them: an edit adds to what the
/// template says, and takes away only what the agent added.
///
/// # The tools
///
/// [`tools`](Self::tools) is the one member a create does not name: an
/// agent is made with none, and given them by an edit. It is an
/// object, keyed by tool template, so that one tool is added by one
/// `add` and taken by one `remove`, each naming its own key and
/// reading nothing of the rest: `{"op":"add","path":"/tools/<id>",
/// "value":{}}`, `{"op":"remove","path":"/tools/<id>"}`. It is the one
/// member that changes while the agent's container runs, whatever the
/// agent is doing: see
/// [`edit`](crate::daemon::endpoints::agents::edit) for how each
/// change is made.
///
/// # What is not here
///
/// The template, the index, who made the agent and when: none of them
/// changes after the create. Nor is what the agent's program declares:
/// the tools it has as dependencies are its registration's to say.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Editable {
    /// The name, unique among the caller's agents; another's is the
    /// edit's `InUse`. `null`, the agent has no name, and is reached
    /// once and for all only.
    #[serde(default)]
    pub name: Option<String>,
    /// The agent's own provider, where its template names none.
    /// `null`, it has none, and the daemon chooses a provider at each
    /// start. A result that names one, the template naming one, is
    /// the edit's error. A result whose provider differs, the agent's
    /// container running, is answered `Active`.
    #[serde(default)]
    pub provider: Option<Identity>,
    /// Volumes of the provider in effect — the template's, or this
    /// document's — as the agent is to mount them after its
    /// template's own: see [`VolumeMount`]. Ordered, and applied in
    /// order; no mount's path, in any list, is a prefix of another's.
    /// With no provider in effect, an entry is the edit's error; so
    /// is one naming a volume the provider in effect does not list.
    #[serde(default)]
    pub volume_mounts: Vec<VolumeMount>,
    /// Files of providers' volumes served live across the daemon,
    /// mounted one each over FUSE after the template's own: see
    /// [`FuseMount`].
    #[serde(default)]
    pub fuse_file_mounts: Vec<FuseMount>,
    /// Directories of providers' volumes served live across the
    /// daemon, mounted one each over FUSE after the template's own:
    /// see [`FuseMount`].
    #[serde(default)]
    pub fuse_directory_mounts: Vec<FuseMount>,
    /// The tools the agent's record lists, each keyed by the id of the
    /// tool template it is made from, its value where it runs: `{}`
    /// for a tool of this daemon, or another daemon. See [`Listing`].
    /// One tool to a template: the same template is not listed here
    /// and on another daemon at once, or on two.
    #[serde(default)]
    pub tools: BTreeMap<String, Listing>,
}
