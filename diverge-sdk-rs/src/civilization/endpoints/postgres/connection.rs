//! One connection open through the database.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::shared::listing::Keyed;
use super::Container;
use super::compartments::Compartment;

/// One connection a container holds open through the database now: the
/// civilization's number for it, the container, which of its compartments
/// the connection reaches, and when the connection was opened. A container holding several is listed once per connection,
/// each by its id. A list sends them oldest opened first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Connection {
    /// The civilization's number for this connection, given when it is
    /// opened and never again: what tells two connections of one
    /// container apart, and what a listing keys by. Nothing else is
    /// read into it.
    pub id: u64,
    /// Who holds it: see [`Holder`]. Flattened, so the item carries
    /// `container` or `client`, one of the two.
    #[serde(flatten)]
    pub holder: Holder,
    /// The compartment it reaches, the one the container's driver
    /// named: see [`Compartment`].
    pub compartment: Compartment,
    /// When the container opened it, by the civilization's clock. On the wire
    /// an RFC 3339 timestamp in UTC.
    pub opened: DateTime<Utc>,
}

/// Who holds a connection open. Externally tagged, snake case, and
/// flattened into its [`Connection`]: `"container":…` or `"client":…`,
/// exactly one of them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "PostgresConnectionHolder")]
#[serde(rename_all = "snake_case")]
pub enum Holder {
    /// A container, whose driver opened it: see [`Container`].
    Container(Container),
    /// Whoever opened it with a
    /// [`compartments::connect`](super::compartments::connect): the
    /// account, or the agent or tool the request came from.
    Client(Creator),
}

/// Keyed by the id: a container holding several connections is
/// listed once per connection, and the id tells them apart.
impl Keyed for Connection {
    type Key = u64;

    fn key(&self) -> u64 {
        self.id
    }
}
