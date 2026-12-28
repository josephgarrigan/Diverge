//! What narrows a list of tools.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::civilization::reference;
use crate::shared::containers::info::{Mode, Scope};

/// The filter over tools: every member optional, and every
/// one given a condition a tool passes or does not. In a [list
/// request](super::Frame) it is flattened into the request and narrows
/// what the civilization sends. A filter with no member given passes every
/// tool.
///
/// # Any one of, every one of
///
/// A member that lists candidates matches a tool that is of any one
/// of them, owned by any one of them, was made by any one of them, or
/// is of any one of their modes or scopes; `agents` a tool every one
/// of them has; `all_tags` a tool that carries every one of
/// them, `any_tags` one that carries any one of them. An empty list is
/// absent, and matches every tool.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Filter {
    /// Exactly these tools, each by what names it once and for all:
    /// its template and whose it is. See
    /// [`Key`](crate::shared::permission::tools::Key).
    /// Absent when empty, and then any tool.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<crate::shared::permission::tools::Key>,
    /// Of any one of these templates, by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
    /// Owned by any one of these: an agent, by name or once and for
    /// all; nobody in particular; or another civilization — see
    /// [`reference::Owner`].
    /// Absent when empty, and then any owner.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<reference::Owner>,
    /// Made by any one of these, directly: see
    /// [`Creator`](crate::civilization::creator::Creator). Absent when
    /// empty, and then made by anybody.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creators: Vec<Creator>,
    /// Of an image whose `mode` is any one of these, lazy or eager:
    /// see [`Mode`]. Absent when empty, and then either.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<Mode>,
    /// Of an image whose `scope` is any one of these: see [`Scope`]. Absent
    /// when empty, and then any scope.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scopes: Vec<Scope>,
    /// Whether some agent's last registration declared it, `true`, or
    /// none did, `false`; absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared: Option<bool>,
    /// Whether some agent's record lists it, `true`, or none does,
    /// `false`; absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed: Option<bool>,
    /// Had by every one of these agents, by name, either way. Absent
    /// when empty, and then by any agents, or none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<String>,
    /// Whether its container runs now — the tool has a `run` on its
    /// list item — `true`, or not, `false`; absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_use: Option<bool>,
    /// Every one of these among the tool's tags, as
    /// [`tag`](crate::civilization::endpoints::tools::tag) put
    /// them. Absent when empty, and then any tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all_tags: Vec<String>,
    /// Any one of these among the tool's tags, as
    /// [`tag`](crate::civilization::endpoints::tools::tag) put
    /// them; with `all_tags`, both hold. Absent when empty, and then
    /// any tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any_tags: Vec<String>,
    /// The earliest `created` to list, inclusive; absent, no earliest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_from: Option<DateTime<Utc>>,
    /// The latest `created` to list, inclusive; absent, no latest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_to: Option<DateTime<Utc>>,
}

/// As a grant's `within`: `tools` names records, and
/// `all_tags` and `any_tags` are the tags. Every other member narrows.
impl crate::shared::permission::Only for Filter {
    fn mixed(&self) -> Option<&'static str> {
        crate::shared::permission::mixed(&[!self.tools.is_empty()], !self.all_tags.is_empty() || !self.any_tags.is_empty())
    }
}
