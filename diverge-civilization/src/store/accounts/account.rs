//! One account, as the store holds it.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::accounts::list::server::response;
use diverge_sdk::shared::Identity;

use crate::store::AccountId;

/// One account, as the store holds it: the identity it is, what it is
/// for, its authorizer, its tags, when and by whom it was made, and whether
/// it is an administrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The row's id.
    pub id: AccountId,
    /// The identity the account is.
    pub identity: Identity,
    /// What it is for.
    pub description: Option<String>,
    /// Its authorizer, which nothing is asked of while the account is
    /// an administrator.
    pub authorizer: Authorizer,
    /// Its tags, sorted.
    pub tags: Vec<String>,
    /// When a client's first connection as it last began, or its last
    /// one ended.
    pub last_connected: Option<DateTime<Utc>>,
    /// When it was made.
    pub created: DateTime<Utc>,
    /// Who made it: none, for one the civilization made itself, for an
    /// administrator its configuration names.
    pub creator: Option<Creator>,
    /// Whether it is an administrator: see
    /// [`sync_admins`](super::sync_admins).
    pub admin: bool,
}

impl Account {
    /// The account as a list reports it, `connected` or not.
    pub fn report(&self, connected: bool) -> response::Account {
        response::Account {
            identity: self.identity.clone(),
            description: self.description.clone(),
            authorizer: self.authorizer.clone(),
            connected,
            last_connected: self.last_connected,
            tags: self.tags.clone(),
            created: self.created,
            creator: self.creator.clone(),
            admin: self.admin,
        }
    }
}
