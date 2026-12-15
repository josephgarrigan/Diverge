//! One grant's worth over agents.

use serde::{Deserialize, Serialize};

use crate::shared::permission::{self, Tagging};
use super::{Make, Over, Within};

/// What one grant over agents allows, in one of three shapes told
/// apart on the wire by their very form, as
/// [`permission`](crate::shared::permission) states them: a bare array
/// of [`Make`] actions; an object of [`Over`] actions and how far they
/// reach — every agent, the agents that have the asking tool, the
/// asking agent itself, those never active,
/// the agents listed, or by tags; or an object
/// of tagging actions, how far they reach — as far as the [`Over`]
/// actions may — and which tags. An object
/// that is none of these — an action of one shape among another's, a
/// member missing, a `within` that is not `"any"`, `"attached"`,
/// `"self"`, `"never_active"`, `{"agents":[…]}` or a
/// [`Tags`](crate::shared::permission::Tags) — does not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Permission {
    /// To make: the [`Make`] actions held, as a bare array. Nothing is
    /// judged but that the action is held.
    Make(Vec<Make>),
    /// Over agents that exist: the [`Over`] actions held, reaching
    /// every one of them, the agents that have the asking tool, the
    /// asking agent itself, those never active,
    /// the agents listed, or only those
    /// the [`Tags`](crate::shared::permission::Tags) let through, read as a test.
    Over {
        /// The actions.
        actions: Vec<Over>,
        /// How far: `"any"`, `"attached"`, `"self"`, `"never_active"`,
        /// the agents listed, or the tags as a test. See
        /// [`Within`].
        within: Within,
    },
    /// Tagging agents: putting tags on, taking them off, or both,
    /// reaching as far as an [`Over`](Self::Over) grant may — every
    /// one, the agents that have the asking tool, the asking agent
    /// itself, those never active, the
    /// agents listed, or only those the
    /// [`Tags`](crate::shared::permission::Tags) let through — and
    /// touching any tag or only the ones listed.
    Tags {
        /// `tag`, `untag`, or both.
        actions: Vec<Tagging>,
        /// How far: `"any"`, `"attached"`, `"self"`, `"never_active"`,
        /// the agents listed, or the tags as a test. See [`Within`]: the
        /// reach of a tagging grant is the reach of any grant over
        /// agents, word for word.
        within: Within,
        /// Which tags: `"any"`, or only these.
        tags: permission::Within<Vec<String>>,
    },
}
