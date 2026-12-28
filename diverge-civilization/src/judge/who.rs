//! Who a connection is served for.

use super::Declared;
use crate::store::AccountId;

/// Who is asking, fixed at the handshake: an account, by its id and
/// nothing else — not its identity and not its grants, since both may
/// change while the connection lives, a rename, a role edited, and
/// every request reads them fresh as a [`Standing`](super::Standing);
/// or a container — an agent's or a tool's — by what its program declared at its registration, which nothing
/// changes for the run, and which container it is, whose attachments
/// attaching and detaching change and every request reads fresh.
#[derive(Debug, Clone)]
pub enum Who {
    /// A client's account, an administrator's among them.
    Account(AccountId),
    /// A container, an agent's or a tool's, under the grants its
    /// program declared.
    Container(Declared),
}

impl Who {
    /// The account, when this is one.
    pub fn account(&self) -> Option<AccountId> {
        match self {
            Who::Account(id) => Some(*id),
            Who::Container(_) => None,
        }
    }
}
