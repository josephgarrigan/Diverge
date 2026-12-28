//! The generation the civilization states to one provider.

use std::time::{SystemTime, UNIX_EPOCH};

use diverge_sdk::provider::endpoints::generation::Generation;
use tokio::sync::Mutex;

/// The generation the civilization states on its connections to one
/// provider: what has the provider end the connections the civilization
/// lost without the provider hearing of it — see
/// [`generation`](diverge_sdk::provider::endpoints::generation). The
/// rules:
///
/// 1. **One to an era.** Every connection made in one era of the
///    provider's pool states the same generation: they are the
///    civilization's connections together, and none ends another.
/// 2. **A new era's is greater.** The first statement of an era takes
///    the clock's reading, in microseconds since 1970, and never less
///    than one more than the last generation stated. So a civilization that
///    was restarted states a greater one by the clock, with nothing
///    stored, and a clock set back while the civilization runs changes
///    nothing.
/// 3. **Only forward.** A connection made for an era that is over by
///    the time it states is given the generation of the latest era
///    stated for, and no new one: it joins no pool — see rule 8 of
///    [`pool`](crate::pool) — and what it states ends nothing of the
///    era that followed.
/// 4. **A provider's `Stale` raises it, where it names a greater
///    one**: to one more than the generation the provider answered. A
///    civilization whose clock reads less than it did before a restart is
///    answered stale once, and states a greater on its next
///    connection. A `Stale` that names the generation the civilization
///    states now, or a lesser, was answered to a connection of an era
///    that is over, held to the civilization's own newer connections: it
///    raises nothing, or the next connection would have the provider
///    end those.
#[derive(Debug)]
pub struct Stating(Mutex<Stated>);

/// The last generation stated, and the era it was stated for.
#[derive(Debug)]
struct Stated {
    /// The era, once anything was stated.
    era: Option<u64>,
    /// The generation.
    generation: Generation,
}

impl Default for Stating {
    fn default() -> Self {
        Stating(Mutex::new(Stated { era: None, generation: Generation::from(0) }))
    }
}

impl Stating {
    /// The generation a connection made in `era` states: rules 1 to
    /// 3.
    pub async fn of(&self, era: u64) -> Generation {
        let mut stated = self.0.lock().await;
        if stated.era.is_none_or(|latest| era > latest) {
            let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_micros());
            let least = stated.generation.next();
            stated.generation = Generation::from(clock).max(least);
            stated.era = Some(era);
        }
        stated.generation.clone()
    }

    /// The provider answered a statement stale, against `current`:
    /// rule 4.
    pub async fn stale(&self, current: &Generation) {
        let mut stated = self.0.lock().await;
        if *current > stated.generation {
            stated.generation = current.next();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One era states one generation, and the next a greater.
    #[tokio::test]
    async fn one_to_an_era_and_the_next_greater() {
        let stating = Stating::default();
        let first = stating.of(0).await;
        assert_eq!(stating.of(0).await, first);
        let second = stating.of(1).await;
        assert!(second > first);
    }

    /// A stale answer raises what is stated next above it, in the
    /// same era.
    #[tokio::test]
    async fn a_stale_answer_raises_it() {
        let stating = Stating::default();
        let stated = stating.of(0).await;
        let theirs = stated.next().next().next();
        stating.stale(&theirs).await;
        assert_eq!(stating.of(0).await, theirs.next());
        // One that is not greater changes nothing.
        stating.stale(&stated).await;
        assert_eq!(stating.of(0).await, theirs.next());
        // Nor does the one the civilization states now: it was answered to a
        // connection of an era that is over.
        stating.stale(&theirs.next()).await;
        assert_eq!(stating.of(0).await, theirs.next());
    }

    /// A connection made for an era that is over states the latest
    /// era's generation, and changes nothing.
    #[tokio::test]
    async fn an_era_that_is_over_states_the_latest() {
        let stating = Stating::default();
        let first = stating.of(0).await;
        let second = stating.of(1).await;
        assert!(second > first);
        assert_eq!(stating.of(0).await, second);
        assert_eq!(stating.of(1).await, second);
    }
}
