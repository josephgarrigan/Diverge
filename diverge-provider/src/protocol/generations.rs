//! Which connection of an identity is in which generation.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diverge_sdk::provider::endpoints::generation::Generation;
use diverge_sdk::shared::Identity;
use tokio::sync::{Mutex, watch};

/// Every connection the provider is serving, by the identity it is
/// served under, and the generation each is in: what a
/// [`generation`](diverge_sdk::provider::endpoints::generation)
/// request is judged by, and ends connections through. One per
/// provider, shared by every connection, since a statement on one
/// connection ends others. The rules:
///
/// 1. **Any number of connections to an identity.** A connection
///    joins once its handshake is done — [`join`](Self::join) — and
///    leaves when it ends — [`leave`](Self::leave). Joining ends
///    nothing: a connection is in no generation until it states one.
/// 2. **A statement is held to the identity's other connections**:
///    to the greatest generation any other of them is in. Nothing
///    else is kept: with no other connection in a generation, there
///    is nothing to hold a statement to.
/// 3. **A statement is judged and applied in one step** —
///    [`state`](Self::state), under the one lock — so of two
///    statements at once one is first, and the other is judged by
///    what the first left.
/// 4. **Ending is told, not done.** A connection that is to end is
///    told so, with why, and whoever serves it ends it:
///    [`Member::ended`]. It is in no generation from the telling on,
///    so it counts for nothing while it winds down.
/// 5. **Nothing is taken from a connection that is ending**: one a
///    greater generation ended, or one answered stale, which is told
///    to end only once its answer is written. A statement on either
///    is [`Stated::Ended`].
#[derive(Debug, Default)]
pub struct Generations {
    /// Every connection being served, by its identity.
    members: Mutex<HashMap<Identity, Vec<Entry>>>,
    /// The next connection's number.
    next: AtomicU64,
}

/// One connection, as the record keeps it.
#[derive(Debug)]
struct Entry {
    /// Its number.
    id: u64,
    /// The generation it is in: the last it stated, where that was
    /// taken.
    generation: Option<Generation>,
    /// Whether it stated a stale one: rule 5 of [`Generations`].
    stale: bool,
    /// What tells it to end.
    ended: Arc<watch::Sender<Option<Ended>>>,
}

/// Why a connection is ended by the generations of its identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// Another connection of the identity stated a greater generation
    /// than the one this is in.
    Superseded,
    /// It stated a generation less than the identity's.
    Stale,
}

/// One connection's place in the record: what it states its
/// generation as, what it leaves by, and what says it is to end.
#[derive(Debug, Clone)]
pub struct Member {
    /// The identity the connection is served under.
    identity: Identity,
    /// Its number.
    id: u64,
    /// What tells it to end.
    ended: Arc<watch::Sender<Option<Ended>>>,
}

impl Member {
    /// Resolves once the connection is to end, with why: rule 4 of
    /// [`Generations`]. Never, for a connection nothing ends.
    pub async fn ended(&self) -> Ended {
        let mut ended = self.ended.subscribe();
        loop {
            if let Some(ended) = *ended.borrow_and_update() {
                return ended;
            }
            // The sender is this member's own, so it is there for as
            // long as this waits.
            if ended.changed().await.is_err() {
                return std::future::pending().await;
            }
        }
    }

    /// The connection is to end, for `why`: the first reason given
    /// stands.
    pub fn end(&self, why: Ended) {
        end(&self.ended, why);
    }
}

/// `ended` told `why`, where it was told nothing before.
fn end(ended: &watch::Sender<Option<Ended>>, why: Ended) {
    ended.send_if_modified(|ended| {
        let first = ended.is_none();
        if first {
            *ended = Some(why);
        }
        first
    });
}

/// What became of a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stated {
    /// Taken: the connection is in the generation it stated, and every
    /// other connection of the identity in a lesser one is told to
    /// end.
    Current,
    /// Less than the generation of another connection of the
    /// identity, which this is: the connection is in no generation,
    /// and is the one to end once it is answered.
    Stale(Generation),
    /// The connection is ending — told to end, answered stale, or
    /// gone: nothing of it is taken, and nothing is answered.
    Ended,
}

impl Generations {
    /// A connection past its handshake, served under `identity` from
    /// now on: rule 1.
    pub async fn join(&self, identity: &Identity) -> Member {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let ended = Arc::new(watch::channel(None).0);
        self.members.lock().await.entry(identity.clone()).or_default().push(Entry { id, generation: None, stale: false, ended: Arc::clone(&ended) });
        Member { identity: identity.clone(), id, ended }
    }

    /// The connection of `member` states `generation`: rules 2 to 7 of
    /// the [request](diverge_sdk::provider::endpoints::generation),
    /// in one step.
    pub async fn state(&self, member: &Member, generation: Generation) -> Stated {
        let mut members = self.members.lock().await;
        let Some(entries) = members.get_mut(&member.identity) else {
            return Stated::Ended;
        };
        // Rule 5 of the record.
        if !entries.iter().any(|entry| entry.id == member.id && !entry.stale && entry.ended.borrow().is_none()) {
            return Stated::Ended;
        }
        // What the statement is held to: rule 2 of the record.
        let current = entries.iter().filter(|entry| entry.id != member.id).filter_map(|entry| entry.generation.as_ref()).max();
        if let Some(current) = current
            && generation < *current
        {
            let current = current.clone();
            // In no generation from here, and stating no more: what
            // it was in is let go.
            for entry in entries.iter_mut().filter(|entry| entry.id == member.id) {
                entry.generation = None;
                entry.stale = true;
            }
            return Stated::Stale(current);
        }
        for entry in entries.iter_mut() {
            if entry.id == member.id {
                entry.generation = Some(generation.clone());
            } else if entry.generation.as_ref().is_some_and(|theirs| *theirs < generation) {
                // Rule 4 of this record: told, and in none from here.
                entry.generation = None;
                end(&entry.ended, Ended::Superseded);
            }
        }
        Stated::Current
    }

    /// The connection of `member` ended: it is served no more.
    pub async fn leave(&self, member: &Member) {
        let mut members = self.members.lock().await;
        if let Some(entries) = members.get_mut(&member.identity) {
            entries.retain(|entry| entry.id != member.id);
            if entries.is_empty() {
                members.remove(&member.identity);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn civilization() -> Identity {
        Identity { issuer: "https://identity.diverge.network".into(), subject: "ronald.civilization".into() }
    }

    fn of(digits: &str) -> Generation {
        Generation::new(digits).expect("digits")
    }

    async fn told(member: &Member) -> Option<Ended> {
        tokio::time::timeout(Duration::from_millis(50), member.ended()).await.ok()
    }

    #[tokio::test]
    async fn a_second_connection_ends_nothing() {
        let generations = Generations::default();
        let one = generations.join(&civilization()).await;
        let two = generations.join(&civilization()).await;
        assert_eq!(told(&one).await, None);
        assert_eq!(told(&two).await, None);
    }

    #[tokio::test]
    async fn an_equal_generation_joins() {
        let generations = Generations::default();
        let one = generations.join(&civilization()).await;
        let two = generations.join(&civilization()).await;
        assert_eq!(generations.state(&one, of("5")).await, Stated::Current);
        assert_eq!(generations.state(&two, of("5")).await, Stated::Current);
        assert_eq!(told(&one).await, None);
        assert_eq!(told(&two).await, None);
    }

    #[tokio::test]
    async fn a_greater_generation_ends_the_lesser() {
        let generations = Generations::default();
        let old = generations.join(&civilization()).await;
        let unstated = generations.join(&civilization()).await;
        let new = generations.join(&civilization()).await;
        assert_eq!(generations.state(&old, of("5")).await, Stated::Current);
        assert_eq!(generations.state(&new, of("6")).await, Stated::Current);
        assert_eq!(told(&old).await, Some(Ended::Superseded));
        // One that stated nothing is in no generation: nothing ends it.
        assert_eq!(told(&unstated).await, None);
        assert_eq!(told(&new).await, None);
        // Told to end, the old one states nothing more.
        assert_eq!(generations.state(&old, of("9")).await, Stated::Ended);
    }

    #[tokio::test]
    async fn a_lesser_generation_is_stale() {
        let generations = Generations::default();
        let new = generations.join(&civilization()).await;
        let late = generations.join(&civilization()).await;
        assert_eq!(generations.state(&new, of("6")).await, Stated::Current);
        assert_eq!(generations.state(&late, of("5")).await, Stated::Stale(of("6")));
        assert_eq!(told(&new).await, None);
        // Answered stale, it states nothing more: a greater one from
        // it ends nothing.
        assert_eq!(generations.state(&late, of("9")).await, Stated::Ended);
        assert_eq!(told(&new).await, None);
    }

    #[tokio::test]
    async fn the_generation_goes_with_its_last_connection() {
        let generations = Generations::default();
        let new = generations.join(&civilization()).await;
        assert_eq!(generations.state(&new, of("6")).await, Stated::Current);
        generations.leave(&new).await;
        let next = generations.join(&civilization()).await;
        assert_eq!(generations.state(&next, of("5")).await, Stated::Current);
        assert!(generations.members.lock().await.len() == 1);
    }

    #[tokio::test]
    async fn another_identity_is_untouched() {
        let generations = Generations::default();
        let one = generations.join(&civilization()).await;
        let other = Identity { issuer: "https://identity.diverge.network".into(), subject: "ronald.other".into() };
        let two = generations.join(&other).await;
        assert_eq!(generations.state(&one, of("5")).await, Stated::Current);
        assert_eq!(generations.state(&two, of("9")).await, Stated::Current);
        assert_eq!(told(&one).await, None);
    }
}
