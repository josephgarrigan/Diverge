//! What is done to compartments.

use serde::{Deserialize, Serialize};

/// The actions over compartments, which a grant reaches as far as its
/// `within` says. Snake case on the wire: `"get"`, `"list"`,
/// `"delete"`, `"create"`, `"connect"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "PostgresCompartmentsOver")]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Get one, as
    /// [`compartments::get`](crate::civilization::endpoints::postgres::compartments::get)
    /// does.
    Get,
    /// List them, as
    /// [`compartments::list`](crate::civilization::endpoints::postgres::compartments::list)
    /// does; the list sends what the grant reaches.
    List,
    /// Delete one, with every table in it, as
    /// [`compartments::delete`](crate::civilization::endpoints::postgres::compartments::delete)
    /// does.
    Delete,
    /// Make one before any connection has, as
    /// [`compartments::create`](crate::civilization::endpoints::postgres::compartments::create)
    /// does. A compartment not made yet has no tag, so a grant that
    /// reaches by tag alone allows no create.
    Create,
    /// Open a Postgres connection into one, as
    /// [`compartments::connect`](crate::civilization::endpoints::postgres::compartments::connect)
    /// does: every statement the compartment's role may run, over
    /// everything the compartment holds.
    Connect,
}
