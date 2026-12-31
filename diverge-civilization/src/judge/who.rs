//! Who a connection is served for.

use diverge_sdk::civilization::creator::{Client, Creator};
use diverge_sdk::shared::Identity;
use sqlx::PgConnection;

use super::Running;
use crate::store::{self, AccountId, accounts};

/// Who is asking, fixed at the handshake: an account, by its id and
/// nothing else — neither its identity nor its authorizer, which every
/// request reads fresh — or a container, an agent's or a tool's. What
/// either may do is its authorizer's to say: see
/// [`authorizers`](crate::authorizers).
#[derive(Debug, Clone)]
pub enum Who {
    /// A client's account, an administrator's among them.
    Account(AccountId),
    /// A container, an agent's or a tool's.
    Container(Running),
}

impl Who {
    /// The account, when this is one.
    pub fn account(&self) -> Option<AccountId> {
        match self {
            Who::Account(id) => Some(*id),
            Who::Container(_) => None,
        }
    }

    /// The account's identity: `None` for a container, which has none,
    /// and for an account deleted since its client was admitted.
    pub async fn identity(&self, conn: &mut PgConnection) -> Result<Option<Identity>, store::Error> {
        match self {
            Who::Account(id) => Ok(accounts::by_id(conn, *id).await?.map(|account| account.identity)),
            Who::Container(_) => Ok(None),
        }
    }

    /// What the requests make things as, and who sends what they send:
    /// the client, for an account; the container itself, for a
    /// container. `None` is an account deleted since its client was
    /// admitted, which a handler answers as `Unauthorized`.
    pub async fn creator(&self, conn: &mut PgConnection) -> Result<Option<Creator>, store::Error> {
        match self {
            Who::Account(_) => Ok(self.identity(conn).await?.map(|identity| Creator::Client(Client { identity }))),
            Who::Container(running) => Ok(Some(running.stamp.sender())),
        }
    }
}
