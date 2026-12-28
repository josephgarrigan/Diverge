//! What is done to agent templates that exist.

use serde::{Deserialize, Serialize};

/// The actions over agent templates that exist, which a grant reaches
/// as far as its `within` says. Snake case on the wire: `"get"`,
/// `"arguments"`, `"delete"`, `"list"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Get one, as
    /// [`agents::templates::get`](crate::civilization::endpoints::agents::templates::get)
    /// does.
    Get,
    /// See one's arguments: have a
    /// [`get`](crate::civilization::endpoints::agents::templates::get) or a
    /// [`list`](crate::civilization::endpoints::agents::templates::list)
    /// whose request says `"arguments": true` answered with them. It
    /// is held beside `get` or `list` and never in place of either:
    /// alone it answers nothing.
    Arguments,
    /// Delete one, as
    /// [`agents::templates::delete`](crate::civilization::endpoints::agents::templates::delete)
    /// does.
    Delete,
    /// List them, as
    /// [`agents::templates::list`](crate::civilization::endpoints::agents::templates::list)
    /// does; the list sends what the grant reaches.
    List,
}
