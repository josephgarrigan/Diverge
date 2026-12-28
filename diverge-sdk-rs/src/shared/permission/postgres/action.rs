//! What is done with the database.

use serde::{Deserialize, Serialize};

/// The actions over the database, each the endpoint of the same name
/// under [`postgres`](crate::civilization::endpoints::postgres).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Read which database the civilization serves, a remote URL without its
    /// password.
    Get,
    /// List the container connections open through it.
    List,
}
