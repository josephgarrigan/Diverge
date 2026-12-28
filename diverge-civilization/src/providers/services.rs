//! What the civilization keeps of a provider while it is connected.

use std::sync::Arc;

use diverge_sdk::shared::Identity;
use tokio::sync::watch;

use super::{Link, poll_capacity};
use crate::civilization::{Civilization, Kind};
use crate::pool::{Pool, Standing};

/// Keep what the civilization keeps of the provider `identity` beside its
/// connections, for as long as the provider is the civilization's: the one
/// task to a provider, begun with its pool and ended by
/// [`Provider::end`](super::Provider::end). The rules:
///
/// 1. **Of the provider, and of no connection.** The provider's
///    capacity is asked by one poller, and the
///    civilization's Store on it listed once, whatever the number
///    of connections: each picks a connection from the pool when it
///    asks, and opens its listing again on another when the one under
///    it ends.
/// 2. **While the pool has a connection.** They begin when the pool
///    comes to have one, in the capabilities the provider answered
///    then, and end when its era is over: the pool left with none,
///    however briefly. What they kept is let go then — the capacity,
///    the mirror — so that nothing reads what nothing feeds.
/// 3. **The lists are told** when the provider comes to be connected
///    and when it is so no more, and, while it is not, whenever why
///    it is not changes.
/// 4. **The exposures are synced** at both ends of rule 2: what the
///    records want exposed on the provider is opened when it is here,
///    and what was exposed on it is asked for elsewhere when it is
///    gone. A connection lost while others remain needs none: an
///    exposure whose own connection ended asks for its sync itself.
pub async fn serve(civilization: Arc<Civilization>, identity: Identity, pool: Arc<Pool<Link>>) {
    let mut standing = pool.standing();
    loop {
        // Rule 3: down, and saying why as it changes.
        loop {
            let now = standing.borrow_and_update().clone();
            if now.closed {
                return;
            }
            if now.connections > 0 {
                break;
            }
            civilization.live.changed(Kind::Providers);
            if standing.changed().await.is_err() {
                return;
            }
        }
        // What it answered, and the era that is so: read in one step,
        // so that what is kept below is that era's and ends with it.
        // Gone again already, the next is waited for.
        let Some((era, link)) = pool.first_in_era().await else {
            continue;
        };
        // Rule 2: up.
        let cell = civilization.live.provider_up(&identity);
        crate::exposures::sync_soon(&civilization);
        let capabilities = &link.info.capabilities;
        let kept = async {
            tokio::join!(
                poll_capacity(&civilization, &pool, &cell),
                async {
                    if capabilities.images.store {
                        crate::images::keep(&civilization, &identity, &pool).await;
                    }
                },
            );
        };
        tokio::select! {
            () = kept => {}
            () = over(&mut standing, era) => {}
        }
        // Rule 2: down.
        civilization.live.provider_down(&identity).await;
        crate::exposures::sync_soon(&civilization);
    }
}

/// Resolves once the pool's era `era` is over: it was left with no
/// connection.
async fn over(standing: &mut watch::Receiver<Standing>, era: u64) {
    let _ = standing.wait_for(|now| now.era != era).await;
}
