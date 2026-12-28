//! What is done to, and through, providers' records.

use serde::{Deserialize, Serialize};

/// The actions over providers' records, which a grant reaches as far
/// as its `within` says: the providers whose records the `within`
/// reaches, by their tags. Snake case on the wire: `"get"`, `"list"`,
/// `"read"`, `"edit"`, `"delete"`, `"enable"`, `"disable"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Read one, as
    /// [`providers::get`](crate::civilization::endpoints::providers::get) does.
    Get,
    /// List them, as
    /// [`providers::list`](crate::civilization::endpoints::providers::list)
    /// does; the list sends what the grant reaches.
    List,
    /// Ask them for images — whether one can be supplied, and its
    /// manifests, blobs, proof and DIVERGE.md — as
    /// [`images::read`](crate::civilization::endpoints::images::read) does; the
    /// civilization asks only the providers the grant reaches.
    Read,
    /// Change one, as
    /// [`providers::edit`](crate::civilization::endpoints::providers::edit) does.
    Edit,
    /// Delete one, as
    /// [`providers::delete`](crate::civilization::endpoints::providers::delete)
    /// does.
    Delete,
    /// Enable one, as
    /// [`providers::enable`](crate::civilization::endpoints::providers::enable)
    /// does.
    Enable,
    /// Disable one, its runs taken down, as
    /// [`providers::disable`](crate::civilization::endpoints::providers::disable)
    /// does.
    Disable,
}
