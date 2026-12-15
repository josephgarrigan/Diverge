//! One grant's worth over tools.

use serde::{Deserialize, Serialize};

use crate::shared::permission::{self, Tagging};
use super::{Over, Within};

/// What one grant over tools allows, in one of two
/// shapes told apart on the wire by their very form, as
/// [`permission`](crate::shared::permission) states them: an object
/// of [`Over`] actions and how far they reach; or an object
/// of tagging actions, how far they reach, and which tags. There is
/// no making shape: nothing on the wire makes a tool.
/// An object that is neither — an action of one shape among the
/// other's, a member missing, a `within` that is not `"any"`,
/// `"attached"`, `"self"`, `{"tools":[…]}` or a
/// [`Tags`](crate::shared::permission::Tags) — does not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Permission {
    /// Over tools that exist: the [`Over`] actions
    /// held, reaching every one of them, the ones the agent has,
    /// the tool itself, the ones listed, or only those the
    /// [`Tags`](crate::shared::permission::Tags)
    /// let through, read as a test.
    Over {
        /// The actions.
        actions: Vec<Over>,
        /// How far: `"any"`, `"attached"`, `"self"`, the tools
        /// listed, or the tags as a test. See [`Within`].
        within: Within,
    },
    /// Tagging tools: putting tags on, taking them off,
    /// or both, reaching as far as an [`Over`](Self::Over) grant may,
    /// and touching any tag or only the ones listed.
    Tags {
        /// `tag`, `untag`, or both.
        actions: Vec<Tagging>,
        /// How far: `"any"`, `"attached"`, `"self"`, the tools listed,
        /// or the tags as a test. See [`Within`]: the reach of a
        /// tagging grant is the reach of any grant over tools,
        /// word for word.
        within: Within,
        /// Which tags: `"any"`, or only these.
        tags: permission::Within<Vec<String>>,
    },
}
