//! One grant's worth over tool templates.

use serde::{Deserialize, Serialize};

use crate::daemon::grant::{Tagging, Within};
use crate::daemon::endpoints::agents::list::client::request::Filter as AgentsFilter;
use crate::daemon::endpoints::tools::templates::list::client::request::Filter;
use super::{Attach, Make, Over};

/// What one grant over tool templates allows, in one of four shapes
/// told apart on the wire by their very form, as
/// [`grant`](crate::daemon::grant) states them: a bare array of
/// [`Make`] actions; an object of [`Over`] actions and how far they
/// reach; an object of [`Attach`] actions, the templates they reach
/// and the agents they reach; or an object of tagging actions, how
/// far they reach, and which tags. An object that is none of these — an action of one shape
/// among another's, a member missing — does not decode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum Permission {
    /// To make: the [`Make`] actions held, as a bare array. Nothing is
    /// judged but that the action is held.
    Make(Vec<Make>),
    /// Over tool templates that exist: the [`Over`] actions held,
    /// reaching every one of them, or only those the [`Filter`] lets
    /// through, read as a test.
    Over {
        /// The actions.
        actions: Vec<Over>,
        /// How far: `"any"`, or the filter as a test.
        within: Within<Filter>,
    },
    /// Giving agents tools, and taking them: the [`Attach`] actions
    /// held, the templates they reach and the agents they reach —
    /// `{"actions":["attach","detach"],"within":…,"agents":…}`. What
    /// an [`agents::edit`](crate::daemon::endpoints::agents::edit) of
    /// an agent's `tools` is judged by. The rules:
    ///
    /// 1. **One grant carries both reaches.** A tool is added to an
    ///    agent, or taken from it, only where one grant holds the
    ///    action and reaches both the tool's template and the agent.
    ///    Grants only add, but never across this pair: one grant
    ///    reaching the template and another reaching the agent allow
    ///    nothing together.
    /// 2. **It is the whole of what the edit takes.** No `edit` over
    ///    the agent is asked for a change of its `tools`, and no other
    ///    grant over the template. A patch that changes anything else
    ///    of the agent takes `edit` over it for that, as before.
    /// 3. **Another daemon's tool has no template here.** It is
    ///    reached where `within` is `"any"`, or a filter that names
    ///    its template's id among its `ids` and nothing else: a
    ///    filter of tags, creators or dates reaches none. Listing one
    ///    takes `relay` over the daemon's record as well, as any
    ///    request served on another daemon does.
    Attach {
        /// `attach`, `detach`, or both.
        actions: Vec<Attach>,
        /// The templates: `"any"`, or the filter as a test.
        within: Within<Filter>,
        /// The agents: `"any"`, or the agents' list filter as a test.
        agents: Within<AgentsFilter>,
    },
    /// Tagging tool templates: putting tags on, taking them off, or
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
