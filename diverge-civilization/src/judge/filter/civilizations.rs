//! The civilizations filter, as a test.

use diverge_sdk::civilization::endpoints::civilizations::Civilization;
use diverge_sdk::civilization::endpoints::civilizations::list::client::request::Filter;

/// Whether the record, as a list reports it, passes `filter`.
pub fn test(filter: &Filter, civilization: &Civilization) -> bool {
    (filter.ids.is_empty() || filter.ids.contains(&civilization.id))
        && (filter.issuers.is_empty() || filter.issuers.contains(&civilization.civilization.issuer))
        && (filter.creators.is_empty() || filter.creators.contains(&civilization.creator))
        && filter.connected.is_none_or(|wanted| (civilization.connections > 0) == wanted)
        && filter.all_tags.iter().all(|tag| civilization.tags.contains(tag))
        && (filter.any_tags.is_empty() || filter.any_tags.iter().any(|tag| civilization.tags.contains(tag)))
        && filter.created_from.is_none_or(|from| civilization.created >= from)
        && filter.created_to.is_none_or(|to| civilization.created <= to)
}
