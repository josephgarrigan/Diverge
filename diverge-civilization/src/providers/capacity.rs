//! Asking a provider its capacity, again and again, while it is
//! connected.

use std::sync::Arc;
use std::time::Duration;

use diverge_sdk::provider::endpoints::capacity::client::execute;

use super::Link;
use crate::civilization::{Capacity, Civilization, Kind};
use crate::pool::Pool;

/// How long the poller waits, once it has asked, before it asks
/// again: ten seconds, for every provider, and no configuration's to
/// say.
const POLL: Duration = Duration::from_secs(10);

/// Ask the provider whose connections are `pool` its capacity, swap
/// the answer into `cell`, wait, and ask again, for as long as this
/// is run: one poller to a provider, whatever the number of its
/// connections.
///
/// # A connection is picked for each ask
///
/// From the pool, immediately before the ask, and let go with its
/// answer: no connection is the poller's own. An ask that got no
/// connection, or whose connection ended under it, is an ask that was
/// not answered, and the next is made after the wait.
///
/// # The wait starts after the swap
///
/// Ask, swap, then wait [`POLL`] — or less, when the cell is nudged
/// by something that changed the capacity — then ask again. A slow
/// provider stretches the interval rather than piling asks up; a
/// nudge that lands mid-ask is kept and ends the next wait at once.
/// Nothing waits for the answer: a reader reads what the cell holds
/// now.
///
/// # What is said, and what is not
///
/// An answer that differs from the last is the word that the
/// provider's kind changed, on which a list kept open reads the items
/// again and sends the item as changed; the same answer again is
/// nothing. An ask that was not answered leaves the last answer
/// standing.
pub async fn poll_capacity(civilization: &Arc<Civilization>, pool: &Arc<Pool<Link>>, cell: &Capacity) {
    loop {
        let answered = match pool.pick().await {
            Ok(picked) => execute::execute(&picked).await.ok(),
            Err(_) => None,
        };
        if let Some(frame) = answered
            && cell.swap(frame)
        {
            civilization.live.changed(Kind::Providers);
        }
        tokio::select! {
            () = tokio::time::sleep(POLL) => {}
            () = cell.nudged() => {}
        }
    }
}
