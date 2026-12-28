//! What narrows a list of remote civilizations.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::civilization::endpoints::civilizations::CivilizationId;

/// The filter over remote civilizations: every member optional, and every one
/// given a condition a civilization passes or does not. In a list request it
/// narrows what the civilization sends; in a grant it is how far the grant
/// reaches. A filter with no member given passes every civilization.
///
/// # Any one of, every one of
///
/// A member that lists candidates matches a civilization that is any one of
/// them. An empty list is absent, and matches every civilization.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Filter {
    /// Any one of these IDs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<CivilizationId>,
    /// The remote at any one of these issuers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issuers: Vec<String>,
    /// Added by any one of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creators: Vec<Creator>,
    /// Whether this civilization has a connection open to it now: `true`,
    /// its `connections` above `0`; `false`, at `0`; absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Every one of these among its tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all_tags: Vec<String>,
    /// At least one of these among its tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any_tags: Vec<String>,
    /// Added at or after this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_from: Option<DateTime<Utc>>,
    /// Added at or before this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_to: Option<DateTime<Utc>>,
}

/// As a grant's `within`: `ids` names records, and
/// `all_tags` and `any_tags` are the tags. Every other member narrows.
impl crate::shared::permission::Only for Filter {
    fn mixed(&self) -> Option<&'static str> {
        crate::shared::permission::mixed(&[!self.ids.is_empty()], !self.all_tags.is_empty() || !self.any_tags.is_empty())
    }
}
