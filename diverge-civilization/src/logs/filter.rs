//! Which of a log's items a read lets through.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::endpoints::logs::list::client::request::{Exclude, Include, ItemType, Types};

/// Which items are let through, by their kind and by when they were
/// kept: every member that is there must hold. The span of numbers is
/// the read's own. [`Default`] lets every item through.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Only these kinds, as an item's `type` names its own. Empty, none.
    pub include: Option<Vec<String>>,
    /// Every kind but these.
    pub exclude: Option<Vec<String>>,
    /// Kept then or later.
    pub created_from: Option<DateTime<Utc>>,
    /// Kept then or earlier.
    pub created_to: Option<DateTime<Utc>>,
}

impl Filter {
    /// What a logs request asks for: its kinds, as [`Types`] states
    /// them, and its span of time.
    pub fn of(types: &Types, created_from: Option<DateTime<Utc>>, created_to: Option<DateTime<Utc>>) -> Self {
        let (include, exclude) = match types {
            Types::Include(Include { include }) => (Some(names(include)), None),
            Types::Exclude(Exclude { exclude }) => (None, Some(names(exclude))),
            Types::Every(_) => (None, None),
        };
        Filter { include, exclude, created_from, created_to }
    }

    /// The kinds named, and no other.
    pub fn only(kinds: &[&str]) -> Self {
        Filter { include: Some(kinds.iter().map(|kind| (*kind).to_string()).collect()), ..Filter::default() }
    }
}

/// The kinds, each by its name.
fn names(kinds: &[ItemType]) -> Vec<String> {
    kinds.iter().map(|kind| kind.name().to_string()).collect()
}
