//! What is done to accounts that exist.

use serde::{Deserialize, Serialize};

/// The actions over accounts that exist, which a grant reaches as far
/// as its `within` says. Snake case on the wire: `"get"`, `"list"`,
/// `"delete"`, `"edit"`, `"logs"`, `"disconnect"`, `"request"`. A
/// role grant whose `within` is `{"self":true}` reaches the account
/// that holds it, and no other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Get one, as
    /// [`accounts::get`](crate::civilization::endpoints::accounts::get) does.
    Get,
    /// List them, as
    /// [`accounts::list`](crate::civilization::endpoints::accounts::list)
    /// does; the list sends what the grant reaches.
    List,
    /// Delete one, as
    /// [`accounts::delete`](crate::civilization::endpoints::accounts::delete)
    /// does.
    Delete,
    /// Change one, as
    /// [`accounts::edit`](crate::civilization::endpoints::accounts::edit)
    /// does.
    Edit,
    /// Read one's command log, as
    /// [`logs`](crate::civilization::endpoints::logs) does.
    Logs,
    /// Close every connection a client has as one, as
    /// [`accounts::disconnect`](crate::civilization::endpoints::accounts::disconnect)
    /// does.
    Disconnect,
    /// Make a request of them, as
    /// [`requests::create`](crate::civilization::endpoints::requests::create)
    /// does: a request is made of an account it addresses — by itself, by
    /// a tag, or as one of all — only where the grant reaches it.
    Request,
}
