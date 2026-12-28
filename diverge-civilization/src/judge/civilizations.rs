//! Judging requests over, and through, remote civilizations' records.
//!
//! A making action — adding a
//! record — is held or it is not, judged by nothing else; an action over
//! a record — reading, changing, deleting, and using the civilization it
//! reaches, which is `relay` whatever the use — is allowed by a grant that holds it and whose
//! `within` reaches the record — `any`, or the civilizations list filter as
//! [`filter::civilizations::test`] reads it, over the record as a list reports
//! it, its tags and its connection included; a tagging action by a grant
//! that holds it, reaches the record, and covers every tag named. A
//! relay is judged as `relay` over the record its first ID is.

use std::collections::HashMap;

use diverge_sdk::civilization::endpoints::civilizations::list::client::request::Filter;
use diverge_sdk::civilization::endpoints::civilizations::{Civilization, CivilizationId};
use diverge_sdk::civilization::grant::civilizations::{Make, Over, Permission};
use diverge_sdk::civilization::grant::{Tagging, Within};

use super::Standing;
use super::filter;
use crate::store::civilizations::Record;

/// Whether the standing may do the making `action`.
pub fn make(standing: &Standing, action: Make) -> bool {
    if standing.admin() {
        return true;
    }
    standing
        .civilizations()
        .any(|permission| matches!(permission, Permission::Make(makes) if makes.contains(&action)))
}

/// Whether the standing holds `action` over any record at all.
pub fn holds(standing: &Standing, action: Over) -> bool {
    if standing.admin() {
        return true;
    }
    standing
        .civilizations()
        .any(|permission| matches!(permission, Permission::Over { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may do `action` to the record.
pub fn over(standing: &Standing, action: Over, civilization: &Civilization) -> bool {
    if standing.admin() {
        return true;
    }
    standing.civilizations().any(|permission| match permission {
        Permission::Over { actions, within } => actions.contains(&action) && reaches(within, civilization),
        _ => false,
    })
}

/// Every one of `records` the standing may do `action` to, each judged
/// as a list reports it, with the connections `connections` counts
/// for its ID and none where it has no entry:
/// every one of them for an administrator, none without a grant of
/// `action`.
pub fn reached(standing: &Standing, action: Over, records: Vec<Record>, connections: &HashMap<CivilizationId, u64>) -> Vec<Record> {
    records
        .into_iter()
        .filter(|record| over(standing, action, &record.report(connections.get(&record.id).copied().unwrap_or(0))))
        .collect()
}

/// Whether the standing holds the tagging `action` over any record at
/// all.
pub fn holds_tagging(standing: &Standing, action: Tagging) -> bool {
    if standing.admin() {
        return true;
    }
    standing
        .civilizations()
        .any(|permission| matches!(permission, Permission::Tags { actions, .. } if actions.contains(&action)))
}

/// Whether the standing may put `tags` on the record, or take them
/// off, as `action` says: one grant must hold the action, reach the
/// identity, and name every one of the tags or `any`.
pub fn tagging(standing: &Standing, action: Tagging, civilization: &Civilization, tags: &[String]) -> bool {
    if standing.admin() {
        return true;
    }
    standing.civilizations().any(|permission| match permission {
        Permission::Tags {
            actions,
            within,
            tags: scope,
        } => actions.contains(&action) && reaches(within, civilization) && covers(scope, tags),
        _ => false,
    })
}

/// Whether a grant's `within` reaches the record.
fn reaches(within: &Within<Filter>, civilization: &Civilization) -> bool {
    match within {
        Within::Any => true,
        Within::Only(filter) => filter::civilizations::test(filter, civilization),
    }
}

/// Whether a grant's tag scope names every one of `tags`.
fn covers(scope: &Within<Vec<String>>, tags: &[String]) -> bool {
    match scope {
        Within::Any => true,
        Within::Only(allowed) => tags.iter().all(|tag| allowed.contains(tag)),
    }
}
