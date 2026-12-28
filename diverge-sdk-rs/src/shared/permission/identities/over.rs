//! What is done to identities the civilization has.

use serde::{Deserialize, Serialize};

/// The actions over identities the civilization has, which a grant reaches as
/// far as its `within` says. Snake case on the wire: `"get"`,
/// `"list"`, `"login"`, `"delete"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Get one, as
    /// [`identities::get`](crate::civilization::endpoints::identities::get)
    /// does.
    Get,
    /// List them, as
    /// [`identities::list`](crate::civilization::endpoints::identities::list)
    /// does; the list sends what the grant reaches.
    List,
    /// Sign one in again, replacing it, as
    /// [`identities::login`](crate::civilization::endpoints::identities::login)
    /// does for an identity the civilization has already.
    Login,
    /// Delete one, as
    /// [`identities::delete`](crate::civilization::endpoints::identities::delete)
    /// does.
    Delete,
}
