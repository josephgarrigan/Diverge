//! What is done to, and through, remote civilizations' records.

use serde::{Deserialize, Serialize};

/// The actions over remote civilizations' records, which a grant reaches as
/// far as its `within` says. Snake case on the wire: `"get"`, `"list"`,
/// `"edit"`, `"delete"`, `"relay"`. The first four are over the record
/// itself; `relay` is the one permission to USE the civilization the record
/// reaches, whatever the use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// Read one, as
    /// [`civilizations::get`](crate::civilization::endpoints::civilizations::get) does.
    Get,
    /// List them, as
    /// [`civilizations::list`](crate::civilization::endpoints::civilizations::list) does;
    /// the list sends what the grant reaches.
    List,
    /// Change one's description and its address, as
    /// [`civilizations::edit`](crate::civilization::endpoints::civilizations::edit) does.
    Edit,
    /// Delete one, as
    /// [`civilizations::delete`](crate::civilization::endpoints::civilizations::delete)
    /// does.
    Delete,
    /// Use the civilization the record reaches, as the account the record
    /// names. One action for every use, since each of them is this
    /// civilization asking that one for something as that account:
    ///
    /// 1. Relay any request to it, served there: the first ID of a
    ///    request's `relay`, see [`Relay`](crate::shared::relay::Relay).
    /// 2. Ask it for images, as
    ///    [`images::read`](crate::civilization::endpoints::images::read)
    ///    does: the civilization asks only the remote civilizations whose records
    ///    the grant reaches.
    ///
    /// What the civilization reached then allows that account is that
    /// civilization's to judge, by its own grants.
    Relay,
}
