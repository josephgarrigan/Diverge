//! The task that keeps a pool to its rules.

use std::sync::Arc;

use super::{Carries, Pool, TICK};

/// Keep `pool` to its rules until it is closed: at every [`TICK`], and
/// sooner whenever a connection joins or leaves, the pool is tended.
/// What a tending does:
///
/// 1. **Samples every connection**: its rates from the totals its
///    handle counts, whether it is empty, and whether it has taken in
///    a frame since it was last handed a request. Nothing is waited
///    for: every one of those is read off the connection without its
///    lock.
/// 2. **Closes what is retired**, as soon as it is empty.
/// 3. **Opens and closes by [`plan`](super::choose::plan)**: the
///    fewest kept in every phase, the empties wanted once locked in,
///    and the surplus closed — of the connections empty for
///    [`IDLE`](super::IDLE) or more, the longest empty first. An open
///    is a task of the pool's own, counted before it starts.
///
/// One task for a pool's whole life, begun with the pool and ended by
/// its close.
pub(super) async fn maintain<T: Carries>(pool: Arc<Pool<T>>) {
    loop {
        if pool.tend().await {
            return;
        }
        tokio::select! {
            () = tokio::time::sleep(TICK) => {}
            () = pool.stir.notified() => {}
        }
    }
}
