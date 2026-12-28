//! One end of an edge: who sent, or who received.

use serde::{Deserialize, Serialize};

use crate::civilization::key;

/// One party to an [`Event`](super::Event), named once and for all by
/// what never changes and never by its name: an account by its
/// identity, an agent by
/// its template and its index among those made from that template,
/// and a tool by its template and whose it is.
/// Internally tagged on the wire by `kind`, snake case:
/// `{"kind":"account","issuer":…,"subject":…}`,
/// `{"kind":"agent","template":…,"index":…}`,
/// `{"kind":"tool","template":…,"owner":…}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Party {
    /// An account, over an endpoint: its
    /// identity, see [`accounts`](crate::civilization::endpoints::accounts).
    Account {
        /// The identity's issuer.
        issuer: String,
        /// The identity's subject.
        subject: String,
    },
    /// An agent: see [`agents`](crate::civilization::endpoints::agents).
    Agent {
        /// The template it was made from, by id.
        template: String,
        /// Its number among all agents ever made from that template,
        /// as its list item carries it.
        index: u64,
    },
    /// A tool: see [`tools`](crate::civilization::endpoints::tools).
    Tool {
        /// The tool template it was made from, by id.
        template: String,
        /// Whose it is: the agent, nobody in particular, or another
        /// civilization — a tool an agent here lists from it, which is
        /// called by that agent and may ask it something. The
        /// agent's name is not carried: a party is told apart by
        /// what never changes.
        owner: key::Owner,
    },
}
