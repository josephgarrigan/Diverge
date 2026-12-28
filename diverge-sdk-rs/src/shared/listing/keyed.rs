//! What tells one listed item from another.

/// A listed record's key: what tells it from every other item of its
/// list, as the record carries it on the wire — and the one thing a
/// [`Listing`](super::Listing) matches by, so that a `Changed` lands
/// on the item it is about and a `Removed` takes out the right one.
/// A key is the members that never change while the item is listed;
/// a member an edit may change is not in it. Each record states its
/// own, beside its definition:
///
/// - an account: its credential's identity, else its name — an
///   account has one or the other;
/// - a role, a civilization record, an image: its name;
/// - an account, a provider: its identity;
/// - an agent: its template and its index; an agent template or a
///   tool template: its id;
/// - a tool: its template's id and its owner;
/// - a postgres connection, an event: the civilization's number for it;
/// - a postgres compartment: itself, as its `Compartment` names it;
/// - a request: its id.
pub trait Keyed {
    /// The key, owned: compared, never read into.
    type Key: Eq;

    /// This item's key.
    fn key(&self) -> Self::Key;
}
