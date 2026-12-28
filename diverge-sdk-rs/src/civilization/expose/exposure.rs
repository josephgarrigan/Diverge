//! One exposure, as a get and a list answer it.

use serde::{Deserialize, Serialize};

use super::Door;
use crate::civilization::agent_log::Identity;

/// What one [`Expose`](super::Expose) of a tool came to: the door,
/// the provider and the path it has, and either its URL or why it has
/// none. A tool's exposures are its template's, in order.
///
/// ```json
/// {"door":"frontend","provider":{…},"path":"3f9c…","url":"https://…/3f9c…"}
/// {"door":"api","path":"bot","closed":"no connected provider exposes"}
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Exposure {
    /// Which door.
    pub door: Door,
    /// The provider it is exposed on, or would be: the entry's own, or
    /// the one the civilization chose. Absent where the entry names none and
    /// none qualifies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Identity>,
    /// The last part of its URL: the entry's own, or the one the
    /// civilization derived.
    pub path: String,
    /// The whole URL, while the exposure is open: the provider's base
    /// URL for the civilization, a `/`, and the path. Absent while it is
    /// not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Why the exposure is not open, in a sentence, while it is not.
    /// Absent while it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<String>,
}
