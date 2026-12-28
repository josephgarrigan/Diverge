//! What the civilization's pooled connections are held to.

use std::num::{NonZeroU32, NonZeroU64};

use serde::{Deserialize, Serialize};

/// The fewest connections a pool keeps when the document does not
/// say.
const MIN: NonZeroU32 = NonZeroU32::new(1).unwrap();

/// The most connections a pool opens when the document does not say.
const MAX: NonZeroU32 = NonZeroU32::new(128).unwrap();

/// The frames a connection carries in a second, either way, when the
/// document does not say.
const FRAMES: NonZeroU64 = NonZeroU64::new(128).unwrap();

/// The bytes a connection carries in a second, either way, when the
/// document does not say: one megabit.
const BYTES: NonZeroU64 = NonZeroU64::new(125_000).unwrap();

/// The `connections` of `civilization.yaml`: how many connections the civilization
/// keeps to one peer — a provider, or another civilization — and how much
/// one of them carries before it counts as full.
///
/// The civilization reads it at its start, and every [pool](crate::pool)
/// it keeps is held to it.
///
/// The rules of the document:
///
/// 1. **One section for every pool.** The six members are the
///    civilization's, and hold for each peer alike: no peer has its own.
/// 2. **A pool is between `min` and `max` connections.** Each is at
///    least `1`: a `0` is refused, as a key the document does not
///    have is. A `max` that is less than `min` is no error and means
///    `min`: the pool is that many connections, and never another
///    number — see [`most`](Self::most).
/// 3. **Four targets, each for one second of one connection.** The
///    frames it takes in, the frames it sends out, the bytes it takes
///    in and the bytes it sends out, counted as they are on the wire.
///    A connection at any of its targets is full: what is opened next
///    goes on another. Each is at least `1`.
/// 4. **A target is no limit.** Nothing is refused, delayed or cut
///    off for being over one: a target is where the pool sends new
///    work elsewhere, and what it measures against to keep a
///    connection ready.
/// 5. **A member left out is its default**: `min` `1`, `max` `128`,
///    `frames_in` and `frames_out` `128`, and `bytes_in` and
///    `bytes_out` `125000`, one megabit a second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Connections {
    /// The fewest connections a pool keeps open: rule 2.
    pub min: NonZeroU32,
    /// The most connections a pool opens, as written: rule 2. What a
    /// pool goes by is [`most`](Self::most).
    pub max: NonZeroU32,
    /// The frames one connection takes in, in a second, at which it
    /// is full: rule 3.
    pub frames_in: NonZeroU64,
    /// The frames one connection sends out, in a second, at which it
    /// is full: rule 3.
    pub frames_out: NonZeroU64,
    /// The bytes one connection takes in, in a second, at which it is
    /// full: rule 3.
    pub bytes_in: NonZeroU64,
    /// The bytes one connection sends out, in a second, at which it
    /// is full: rule 3.
    pub bytes_out: NonZeroU64,
}

impl Connections {
    /// The most connections a pool opens: `max`, or `min` where `max`
    /// is written less — rule 2. Never less than `min`.
    pub fn most(&self) -> NonZeroU32 {
        self.max.max(self.min)
    }
}

/// Rule 5 of [`Connections`].
impl Default for Connections {
    fn default() -> Self {
        Connections {
            min: MIN,
            max: MAX,
            frames_in: FRAMES,
            frames_out: FRAMES,
            bytes_in: BYTES,
            bytes_out: BYTES,
        }
    }
}
