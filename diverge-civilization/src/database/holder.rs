//! Who holds a connection through the database.

use diverge_sdk::civilization::creator::Creator;

use crate::containers::Key;

/// Who a connection through the database is held by: what the list of
/// open connections names it by, and what a cancel is judged against.
/// The rules:
///
/// 1. **A container's** is held by the container, by its key: its
///    driver opened it, on its run.
/// 2. **A client's** — one opened by a
///    [`compartments::connect`](diverge_sdk::civilization::endpoints::postgres::compartments::connect)
///    — is held by who the request was served for: the account, or
///    the agent or tool the request came from.
/// 3. **A cancel reaches only its holder's own sessions.** Two holders
///    are the same when they are equal, member for member.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Holder {
    /// Rule 1.
    Container(Key),
    /// Rule 2.
    Client(Creator),
}
