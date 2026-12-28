//! One grant's worth over the compartments.

use serde::{Deserialize, Serialize};

use crate::civilization::grant::{Tagging, Within};
use crate::civilization::endpoints::postgres::compartments::list::client::request::Filter;
use super::Over;

/// What one grant over the compartments allows, in one of two shapes
/// told apart on the wire by their very form, as
/// [`grant`](crate::civilization::grant) states them: an object of [`Over`]
/// actions and how far they reach; or an object of tagging actions,
/// how far they reach, and which tags. An object that is neither does
/// not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "PostgresCompartmentsGrant")]
#[serde(untagged, deny_unknown_fields)]
pub enum Permission {
    /// Over compartments: the [`Over`] actions held, reaching every
    /// one of them, or only those the [`Filter`] lets through, read as
    /// a test.
    Over {
        /// The actions.
        actions: Vec<Over>,
        /// How far: `"any"`, or the filter as a test.
        within: Within<Filter>,
    },
    /// Tagging compartments: putting tags on, taking them off, or
    /// both, reaching every one or only those the [`Filter`] lets
    /// through, and touching any tag or only the ones listed.
    Tags {
        /// `tag`, `untag`, or both.
        actions: Vec<Tagging>,
        /// How far: `"any"`, or the filter as a test.
        within: Within<Filter>,
        /// Which tags: `"any"`, or only these.
        tags: Within<Vec<String>>,
    },
}
