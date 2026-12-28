//! The accounts filter, as a test.

use diverge_sdk::civilization::endpoints::accounts::list::client::request::Filter;

use crate::store::accounts::Account;
use diverge_sdk::shared::Identity;

/// Whether `account` passes `filter`, given whether a client is
/// connected as it now and who asks: `self` passes only the account
/// `asker` is, and none where nobody with an identity asks. An account
/// with no creator is let through no filter on creators.
pub fn test(filter: &Filter, account: &Account, connected: bool, asker: Option<&Identity>) -> bool {
    (filter.identities.is_empty() || filter.identities.contains(&account.identity))
        && (!filter.own || asker == Some(&account.identity))
        && (filter.roles.is_empty() || filter.roles.iter().any(|role| account.roles.contains(role)))
        && filter.connected.is_none_or(|wanted| connected == wanted)
        && (filter.creators.is_empty() || account.creator.as_ref().is_some_and(|creator| filter.creators.contains(creator)))
        && filter.all_tags.iter().all(|tag| account.tags.contains(tag))
        && (filter.any_tags.is_empty() || filter.any_tags.iter().any(|tag| account.tags.contains(tag)))
        && filter.created_from.is_none_or(|from| account.created >= from)
        && filter.created_to.is_none_or(|to| account.created <= to)
}
