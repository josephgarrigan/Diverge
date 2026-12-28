//! The container holding a connection: an agent or a tool.

use serde::{Deserialize, Serialize};

use crate::civilization::reference;

/// One container, as the database knows it: an agent on record,
/// named once and for all — by template and index —
/// since a name may be absent and the civilization answers the form that
/// always names; or a tool, by the template it was made from
/// and whose it is, the owner in its once-and-for-all form, see
/// [`reference::Tool`]. Another civilization's tool holds no connection
/// here, so the owner is never one. On the wire one object with one
/// member, named for the family: `{"agent":{"template":…,"index":…}}`
/// or `{"tool":{"template":…,"owner":…}}`.
///
/// A container reaches three
/// [compartments](crate::civilization::endpoints::postgres::compartments),
/// and holds a connection through one of them at a time: which is the
/// connection's own to say.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Container {
    /// An agent, as [`reference::Agent`] names one.
    Agent(reference::Agent),
    /// A tool, as [`reference::Tool`] names one.
    Tool(reference::Tool),
}
