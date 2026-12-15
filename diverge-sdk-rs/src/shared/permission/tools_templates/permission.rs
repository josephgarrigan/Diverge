//! One grant's worth over tool templates.

use serde::{Deserialize, Serialize};

use crate::shared::permission::{self, Tagging};
use super::{Attach, Make, Over, Within};
use crate::shared::permission::agents;

/// What one grant over tool templates allows, in one of four shapes told
/// apart on the wire by their very form, as
/// [`permission`](crate::shared::permission) states them: a bare array
/// of [`Make`] actions; an object of [`Over`] actions and how far they
/// reach; an object of [`Attach`] actions, the templates they reach
/// and the agents they reach; or an object of tagging actions, how far they
/// reach, and which tags. An object that is none of these — an action
/// of one shape among another's, a member missing, a `within` that is
/// not `"any"`, `"attached"`, `{"ids":[…]}` or a
/// [`Tags`](crate::shared::permission::Tags) — does not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Permission {
    /// To make: the [`Make`] actions held, as a bare array. Nothing is
    /// judged but that the action is held.
    Make(Vec<Make>),
    /// Over tool templates that exist: the [`Over`] actions held, reaching
    /// every one of them, the templates of the tools the agent has, the
    /// ones listed, or only those the
    /// [`Tags`](crate::shared::permission::Tags) let through,
    /// read as a test.
    Over {
        /// The actions.
        actions: Vec<Over>,
        /// How far: `"any"`, `"attached"`, the tool templates listed, or the tags as a test.
        within: Within,
    },
    /// Giving agents tools, and taking them: the [`Attach`] actions
    /// held, the templates they reach and the agents they reach,
    /// `{"actions":["attach"],"within":…,"agents":…}`. The rules:
    ///
    /// 1. **One grant carries both reaches.** It allows an edit of an
    ///    agent's `tools` only where it reaches both the template
    ///    added or taken and the agent. Two grants, one reaching the
    ///    template and another the agent, allow nothing together.
    /// 2. **It is the whole of what such an edit takes.** No `edit`
    ///    over the agent is asked beside it, and no other grant over
    ///    the template.
    /// 3. **Another daemon's tool has no template here.** It is
    ///    reached where `within` is `"any"` or lists its template's
    ///    id, never by a tag.
    Attach {
        /// `attach`, `detach`, or both.
        actions: Vec<Attach>,
        /// The templates: `"any"`, `"attached"`, the tool templates
        /// listed, or the tags as a test.
        within: Within,
        /// The agents: see [`agents::Within`].
        agents: agents::Within,
    },
    /// Tagging tool templates: putting tags on, taking them off, or both,
    /// reaching as far as an [`Over`](Self::Over) grant may, and
    /// touching any tag or only the ones listed.
    Tags {
        /// `tag`, `untag`, or both.
        actions: Vec<Tagging>,
        /// How far: `"any"`, `"attached"`, the tool templates listed, or the tags as a test.
        within: Within,
        /// Which tags: `"any"`, or only these.
        tags: permission::Within<Vec<String>>,
    },
}
