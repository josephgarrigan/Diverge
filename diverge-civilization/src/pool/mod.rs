//! The connections the civilization keeps to one peer — a provider, or
//! another civilization — and which of them a request goes on.
//!
//! A [`Pool`] is one peer's. It is for the connections on which the
//! civilization is the one that asks: every connection to a provider,
//! whichever end dialled, and every connection it dials to another
//! civilization. It is never for a client of the civilization's.
//!
//! # The rules
//!
//! 1. **It knows connections, never requests.** What a pool has of a
//!    connection is its four meters, whether anything is open on it —
//!    the wire's own count, which nobody has to keep in step — and
//!    whether it has taken in a frame since it was last handed
//!    something. It learns nothing of what a request is or costs, and
//!    a request, once on a connection, stays on it.
//! 2. **Every connection is metered** from the moment it joins: see
//!    [`Rates`]. Its load is the worst of its four rates against the
//!    civilization's targets, which are soft: a full connection is one new
//!    work is sent elsewhere from, and nothing is refused or slowed.
//! 3. **A request is drawn a connection, weighted by room**: see
//!    [`regular`](choose::regular). Of the connections in use and
//!    under target, and the one ready empty connection, each is as
//!    likely as it has room, so an idle one is the likeliest and a
//!    burst is spread rather than stacked; a connection handed a
//!    request and silent since is passed over, which is what keeps
//!    one that died from being handed everything.
//! 4. **Empties are kept ready, and the surplus dropped**: see
//!    [`plan`](choose::plan). One unused connection whenever possible,
//!    more while empties were being used up, never fewer than `min`
//!    connections nor more than `max`; an empty one beyond that closed
//!    once it has been empty for [`IDLE`]. What goes on an empty
//!    connection goes on the one used most recently — see
//!    [`empty`](choose::empty) — so that the rest stay empty and come
//!    to be closed.
//! 5. **A pool with no connection is in bootstrap**, and stays in it
//!    for [`WINDOW`] after its first connection joins: every request
//!    gets a connection of its own, opened for it, up to `max` — see
//!    [`bootstrap`](choose::bootstrap). That is how a peer that just
//!    came up meets everything that was waiting for it, without all
//!    of it landing on the first connection. After the window the pool
//!    is locked in: a request goes on a connection that exists, and
//!    none is opened for it.
//! 6. **A failed open, or a connection lost as soon as it was made,
//!    begins a pause** of [`PAUSE`], in which the pool opens nothing.
//!    A request that finds no connection then is told so at once,
//!    with why. Outside the pause a request that finds none has one
//!    opened for it, as rule 5 says, and waits for it: so a peer
//!    that is down is dialled for the pool's fewest once a pause,
//!    and by each request that asks between pauses, never by one
//!    twice.
//! 7. **A peer that opens its own connections has a pool that opens
//!    none**: it meters and balances across what it was given, and
//!    closes nothing.
//! 8. **Each time a pool is left with no connection, its era is
//!    over.** A connection is made in an era — the one its maker
//!    read when it made the connection its peer's own, which is
//!    where a provider is told the generation the connection is of
//!    — and one that comes to join after that era is over is closed
//!    and not entered: made again, where the pool is the one that
//!    opens.
//! 9. **The connections of a pool agree**: see [`Carries`]. They
//!    are one peer's, and one that says otherwise of its peer than
//!    those there is closed and not entered.
//!
//! [`Picked`] is one connection lent for one request; [`Opener`] how a
//! pool opens one, and [`Opened`] what it is handed; [`Down`] why a
//! request got none.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in. The
//! decisions are in [`choose`], each a function of what the pool
//! sees.

use std::time::Duration;

pub mod choose;
mod maintain;
mod picked;
#[allow(clippy::module_inception)]
mod pool;
mod rates;

pub use picked::*;
pub use pool::{Carries, Down, Opened, Opener, Pool, Standing};
pub use rates::*;

/// The half-life of a connection's rates: how fast what it carried is
/// forgotten. Also how long an empty connection taken for want of
/// room is remembered, for the empties a pool keeps ready.
pub const HALF_LIFE: Duration = Duration::from_secs(10);

/// How long a pool opens nothing after an open that failed, or a
/// connection lost as soon as it was made: the pause every supervisor
/// of the civilization's takes before it tries again.
pub const PAUSE: Duration = Duration::from_secs(5);

/// How long a pool stays in bootstrap after its first connection
/// joins: three pauses, so that everything that was waiting on the
/// peer has its first try and two more.
pub const WINDOW: Duration = Duration::from_secs(PAUSE.as_secs() * 3);

/// How long a connection is empty before it may be closed as surplus.
pub const IDLE: Duration = Duration::from_secs(15);

/// How often a pool is tended: its rates sampled, and its connections
/// opened and closed.
pub const TICK: Duration = Duration::from_secs(1);

/// How near the lowest load a connection's load is to count as equal
/// to it, as a fraction of a target, where every connection is full
/// and the lowest load is taken: among equals, the one picked longest
/// ago.
pub const MARGIN: f64 = 0.05;
