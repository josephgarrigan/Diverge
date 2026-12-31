//! One exposure, as a tool template names it.

use serde::{Deserialize, Serialize};

use super::Door;
use crate::civilization::agent_log::Identity;

/// One door of a tool, to be reached at a public URL: see
/// [`expose`](super).
///
/// ```json
/// {"door":"frontend"}
/// {"door":"api","provider":{"issuer":"…","subject":"…"},"path":"bot"}
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Expose {
    /// Which door: one the image's document states. No agent is given
    /// a tool whose template exposes a door its image does not state,
    /// by rule 10 of [`expose`](super).
    pub door: Door,
    /// The provider that serves the URL, by its [`Identity`], as the
    /// civilization knows it. Absent, the civilization chooses, by rule 2 of
    /// [`expose`](super). A provider the civilization has no record of is
    /// the error of whatever names the entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Identity>,
    /// The last part of the URL: one
    /// [`path::valid`](crate::provider::endpoints::expose::path::valid)
    /// states, and any other is the error of whatever names the
    /// entry. Named only where the image's scope is `template`. Absent,
    /// the civilization derives it. Both are rule 3 of
    /// [`expose`](super).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}
