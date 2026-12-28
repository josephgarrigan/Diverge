//! Which connection a request goes on, and how many a pool wants:
//! every decision a pool makes, as a function of what it sees.
//!
//! Nothing here waits, reads a clock or touches a connection: each
//! takes what the pool saw and says what to do, so that every rule of
//! [`pool`](super) can be read, and tried, by itself.

use std::time::Duration;

use super::{MARGIN, TICK};

/// One connection, as a choice sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// Its load: `1` or more is full.
    pub load: f64,
    /// Whether anything is open on it, or was just picked for it.
    pub in_use: bool,
    /// Whether it was handed a request and has taken in no frame
    /// since.
    pub passed: bool,
    /// Whether it is retired: picked only when nothing else is there.
    pub retiring: bool,
    /// When it was last picked, as a number that only grows: the
    /// least is the one picked longest ago.
    pub turn: u64,
}

/// A connection chosen, by its place in what was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Take {
    /// Which.
    pub index: usize,
    /// Whether it is an empty connection taken for want of room: there
    /// were connections in use, and every one of them was full. What
    /// the pool counts to know how many empties to keep ready. An
    /// empty one taken because those in use were passed over is not
    /// counted: a connection silent for a moment says nothing of how
    /// much room there is.
    pub overflow: bool,
}

/// The connection a request goes on once the pool has locked in.
/// `draw` is a number drawn uniformly from `0` up to `1`, which is
/// what rule 1 falls on. The rules, in order:
///
/// 1. **A draw, weighted by room.** The candidates are the
///    connections something is open on that are neither full, nor
///    passed over, nor retired, and the one empty connection
///    [`empty`] gives. Each is drawn with a weight of the room it has,
///    one less its load, so the more room a connection has the
///    likelier it is: an idle one, with the most, is the likeliest.
///    Loads are measured once a [`TICK`], so a burst that arrives
///    before they move sees the same weights throughout, and is
///    spread across the candidates rather than stacked on one.
/// 2. **One empty connection, and only one, is drawn from.** The rest
///    stay empty, are seen to be surplus, and are closed: were every
///    empty one drawn from, a light and steady use would touch each
///    of them and none would ever be closed.
/// 3. **Else that empty one, its room or none**: an empty connection
///    whose rates have not decayed under a target, where nothing has
///    room.
/// 4. **Else the lowest load of all that is not passed over**, full
///    or not: the targets refuse nothing.
/// 5. **Else one that is passed over: the one handed a request most
///    recently.** Every connection is silent since it was last handed
///    something, and the one silent longest is the likeliest to be
///    dead: a burst that outruns the first answers stacks on the
///    connection that was live a moment ago, and none of it goes to
///    one that has said nothing for long.
/// 6. **Else a retired one**, by rules 4 and 5: a connection that is
///    to be closed is used before a request is refused.
/// 7. **None**, where there is no connection at all.
///
/// An empty connection taken is for want of room — what the pool
/// counts to know how many empties to keep ready — only where there
/// were connections in use and every one of them was full.
pub fn regular(seen: &[Seen], draw: f64) -> Option<Take> {
    let spare = empty(seen);
    let mut used = seen.iter().filter(|one| one.in_use && !one.retiring).peekable();
    let full = used.peek().is_some() && used.all(|one| one.load >= 1.0);
    // Rules 1 and 2.
    let candidates: Vec<(usize, f64)> = seen
        .iter()
        .enumerate()
        .filter(|(index, one)| (one.in_use && !one.passed && !one.retiring && one.load < 1.0) || Some(*index) == spare)
        .map(|(index, one)| (index, (1.0 - one.load).max(0.0)))
        .collect();
    if let Some(index) = weighted(&candidates, draw) {
        return Some(Take { index, overflow: Some(index) == spare && full });
    }
    // Rule 3.
    if let Some(index) = spare {
        return Some(Take { index, overflow: full });
    }
    // Rules 3 to 5.
    let index = lowest(seen, |one| !one.retiring && !one.passed)
        .or_else(|| latest(seen, |one| !one.retiring))
        .or_else(|| lowest(seen, |one| !one.passed))
        .or_else(|| latest(seen, |_| true))?;
    Some(Take { index, overflow: false })
}

/// Of `candidates`, each a connection's place and its weight, the one
/// `draw` falls on: each takes a share of the range from `0` up to `1`
/// in proportion to its weight, in the order given. `None` where they
/// weigh nothing together.
fn weighted(candidates: &[(usize, f64)], draw: f64) -> Option<usize> {
    let total: f64 = candidates.iter().map(|(_, weight)| weight).sum();
    if total <= 0.0 {
        return None;
    }
    let mut at = draw.clamp(0.0, 1.0) * total;
    for &(index, weight) in candidates {
        if weight > 0.0 && at < weight {
            return Some(index);
        }
        at -= weight;
    }
    // A draw at the very top falls on the last that weighs anything.
    candidates.iter().rev().find(|(_, weight)| *weight > 0.0).map(|&(index, _)| index)
}

/// The empty connection a request is given, if there is one that is
/// not retired. The rules:
///
/// 1. **The one used most recently, of those under their target.**
///    Work that goes on an empty connection goes on the one that is
///    warm, again and again, so that the others stay empty, are seen
///    to be surplus, and are closed. Taken in turn instead, every
///    empty connection would be used a little, and none would ever
///    have been empty long enough to close.
/// 2. **Else the lowest load.** An empty connection whose rates have
///    not yet decayed under a target — it carried much, a moment ago
///    — is taken only where there is no other.
pub fn empty(seen: &[Seen]) -> Option<usize> {
    latest(seen, |one| !one.in_use && !one.retiring && one.load < 1.0).or_else(|| lowest(seen, |one| !one.in_use && !one.retiring))
}

/// Rule 1's choice among those `wanted` lets through: the lowest
/// load, and of those within [`MARGIN`] of it the one picked longest
/// ago.
fn lowest(seen: &[Seen], wanted: impl Fn(&Seen) -> bool) -> Option<usize> {
    let least = seen.iter().filter(|one| wanted(one)).map(|one| one.load).fold(f64::INFINITY, f64::min);
    seen.iter().enumerate().filter(|(_, one)| wanted(one) && one.load <= least + MARGIN).min_by_key(|(_, one)| one.turn).map(|(index, _)| index)
}

/// Among those `wanted` lets through, the one picked most recently.
fn latest(seen: &[Seen], wanted: impl Fn(&Seen) -> bool) -> Option<usize> {
    seen.iter().enumerate().filter(|(_, one)| wanted(one)).max_by_key(|(_, one)| one.turn).map(|(index, _)| index)
}

/// What a request does while its pool is in bootstrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boot {
    /// An empty connection is ready: this one.
    Take(usize),
    /// A connection is opened for the request, and waited for.
    Open,
    /// None can be opened: this one is shared, by the rules of
    /// [`regular`].
    Share(Take),
    /// There is no connection, and none can be opened.
    Down,
}

/// The connection a request goes on while its pool is in bootstrap:
/// its own. The rules, in order:
///
/// 1. **An empty one that is ready**: see [`empty`].
/// 2. **Else one opened for it**, where the pool may open one —
///    `may_open`: it can dial, it is under its most, and it is not in
///    its pause.
/// 3. **Else shared**, by the rules of [`regular`] on `draw`: at the
///    most, or where the pool does not dial.
/// 4. **Else down.**
pub fn bootstrap(seen: &[Seen], may_open: bool, draw: f64) -> Boot {
    if let Some(index) = empty(seen) {
        return Boot::Take(index);
    }
    if may_open {
        return Boot::Open;
    }
    match regular(seen, draw) {
        Some(take) => Boot::Share(Take { overflow: false, ..take }),
        None => Boot::Down,
    }
}

/// What a pool has, as its maintainer counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    /// Its connections, the retired ones left out.
    pub total: usize,
    /// How many of those are empty.
    pub empties: usize,
    /// How many more are being opened.
    pub opening: usize,
    /// How many empty connections were taken for want of room in the
    /// last half-life, since the pool locked in.
    pub taken: usize,
    /// How long the pool has had no empty connection: nothing where
    /// it has one.
    pub no_empty_for: Option<Duration>,
    /// Whether the pool is in bootstrap.
    pub bootstrap: bool,
    /// Whether the pool may open a connection now: it dials, and is
    /// not in its pause.
    pub may_open: bool,
    /// Whether the pool closes connections at all: one that cannot
    /// open them closes none.
    pub may_close: bool,
    /// The fewest it keeps.
    pub min: usize,
    /// The most it opens.
    pub most: usize,
}

/// What a maintainer does about what it counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    /// How many connections to open.
    pub open: usize,
    /// How many empty connections may be closed, of those that have
    /// been empty long enough.
    pub close: usize,
}

/// How many connections a pool opens and closes. The rules:
///
/// 1. **Never fewer than `min`.** Whatever is short of it is opened
///    at once, in every phase.
/// 2. **In bootstrap, nothing more.** Every request opens its own
///    connection then, so a spare opened beside it would be one too
///    many: and none is closed.
/// 3. **Once locked in, the empties wanted are as many as were taken
///    for want of room in the last half-life, and never fewer than
///    one.** What the pool used up lately is what it expects to use
///    next.
/// 4. **The one standing spare waits a tick.** Where nothing was
///    taken for want of room, the spare is opened only once the pool
///    has had no empty connection for a whole [`TICK`]: a request
///    that lasts milliseconds on the pool's one connection opens
///    none.
/// 5. **Never more than `most`**, the opens under way counted.
/// 6. **The surplus may be closed**: the empties beyond those wanted,
///    never below `min`. Which of them, and when, is the pool's:
///    those empty long enough.
/// 7. **A pool that cannot open does neither.**
pub fn plan(facts: &Facts) -> Plan {
    let in_use = facts.total.saturating_sub(facts.empties);
    // Rules 2 and 3.
    let spares = if facts.bootstrap { 0 } else { facts.taken.max(1) };
    let wanted = if facts.bootstrap { facts.total } else { in_use + spares };
    // Rules 1 and 5.
    let wanted = wanted.max(facts.min).min(facts.most.max(facts.min));
    let have = facts.total + facts.opening;
    let mut open = 0;
    // Rule 7.
    if facts.may_open {
        // Rule 1.
        let floor = facts.min.saturating_sub(have);
        let beyond = wanted.saturating_sub(have).saturating_sub(floor);
        // Rule 4.
        let waited = facts.no_empty_for.is_some_and(|spell| spell >= TICK);
        open = floor + if facts.taken > 0 || waited { beyond } else { 0 };
    }
    // Rules 2, 6 and 7.
    let close = if facts.bootstrap || !facts.may_close { 0 } else { facts.total.saturating_sub(wanted).min(facts.empties.saturating_sub(spares)) };
    Plan { open, close }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(load: f64, in_use: bool, turn: u64) -> Seen {
        Seen { load, in_use, passed: false, retiring: false, turn }
    }

    /// Each candidate takes a share of the draw in proportion to its
    /// room: here 0.4, 0.8 and the empty one's 1.0, of 2.2.
    #[test]
    fn the_draw_is_weighted_by_room() {
        let seen = [one(0.6, true, 1), one(0.2, true, 2), one(0.0, false, 0)];
        assert_eq!(regular(&seen, 0.0), Some(Take { index: 0, overflow: false }));
        assert_eq!(regular(&seen, 0.18), Some(Take { index: 0, overflow: false }));
        assert_eq!(regular(&seen, 0.19), Some(Take { index: 1, overflow: false }));
        assert_eq!(regular(&seen, 0.54), Some(Take { index: 1, overflow: false }));
        assert_eq!(regular(&seen, 0.55), Some(Take { index: 2, overflow: false }));
        assert_eq!(regular(&seen, 1.0), Some(Take { index: 2, overflow: false }));
    }

    /// A full connection is never drawn, and only the warm empty one
    /// of several is.
    #[test]
    fn the_full_and_the_surplus_are_not_drawn() {
        let seen = [one(1.2, true, 1), one(0.0, false, 2), one(0.0, false, 7)];
        for draw in [0.0, 0.5, 0.99] {
            assert_eq!(regular(&seen, draw), Some(Take { index: 2, overflow: true }));
        }
    }

    /// An empty connection is taken once every one in use is full, and
    /// that is counted.
    #[test]
    fn an_empty_one_when_every_one_in_use_is_full() {
        let seen = [one(1.4, true, 1), one(1.0, true, 2), one(0.0, false, 0)];
        assert_eq!(regular(&seen, 0.3), Some(Take { index: 2, overflow: true }));
    }

    /// An empty one still over its target is taken where nothing has
    /// room.
    #[test]
    fn an_empty_one_over_its_target_where_nothing_has_room() {
        let seen = [one(1.4, true, 1), one(1.1, false, 0)];
        assert_eq!(regular(&seen, 0.3), Some(Take { index: 1, overflow: true }));
    }

    /// The first request of a pool with only empties is no overflow.
    #[test]
    fn the_first_use_of_an_empty_pool_is_no_overflow() {
        let seen = [one(0.0, false, 0), one(0.0, false, 1)];
        assert_eq!(regular(&seen, 0.0), Some(Take { index: 1, overflow: false }));
    }

    /// Of several empties the one used most recently is taken, so
    /// the others stay empty; one still over its target only where
    /// there is no other.
    #[test]
    fn the_warm_empty_one_is_taken_again() {
        let seen = [one(0.0, false, 2), one(0.1, false, 9), one(0.0, false, 4)];
        assert_eq!(empty(&seen), Some(1));
        assert_eq!(empty(&[one(1.5, false, 9), one(0.0, false, 4)]), Some(1));
        assert_eq!(empty(&[one(1.5, false, 9)]), Some(0));
        assert_eq!(empty(&[one(0.0, true, 1)]), None);
    }

    /// Where every connection is silent since it was handed a
    /// request, the one handed most recently takes the next, and one
    /// silent for long takes none of it.
    #[test]
    fn all_silent_is_the_one_handed_most_recently() {
        let dead = Seen { passed: true, ..one(0.0, true, 3) };
        let live = Seen { passed: true, ..one(0.4, true, 11) };
        assert_eq!(regular(&[dead, live], 0.5), Some(Take { index: 1, overflow: false }));
    }

    /// A connection handed a request and silent since is passed over
    /// while another will do.
    #[test]
    fn a_silent_connection_is_passed_over() {
        let silent = Seen { passed: true, ..one(0.0, true, 0) };
        let seen = [silent, one(0.7, true, 5)];
        assert_eq!(regular(&seen, 0.0), Some(Take { index: 1, overflow: false }));
        // An empty one taken in its place is not taken for want of
        // room.
        assert_eq!(regular(&[silent, one(0.0, false, 3)], 0.0), Some(Take { index: 1, overflow: false }));
        // And taken where nothing else is there.
        assert_eq!(regular(&[silent], 0.0), Some(Take { index: 0, overflow: false }));
    }

    /// With every connection full and none empty, the lowest load
    /// takes it: a target refuses nothing.
    #[test]
    fn full_everywhere_is_the_lowest_load() {
        let seen = [one(3.0, true, 1), one(1.5, true, 2)];
        assert_eq!(regular(&seen, 0.5), Some(Take { index: 1, overflow: false }));
    }

    /// A retired connection is the last resort, and no pool is none.
    #[test]
    fn a_retired_one_last_and_none_for_none() {
        let retired = Seen { retiring: true, ..one(0.0, true, 0) };
        assert_eq!(regular(&[retired, one(2.0, true, 1)], 0.5), Some(Take { index: 1, overflow: false }));
        assert_eq!(regular(&[retired], 0.5), Some(Take { index: 0, overflow: false }));
        assert_eq!(regular(&[], 0.5), None);
    }

    /// In bootstrap a request takes an empty connection, else opens
    /// its own, else shares, else is down.
    #[test]
    fn bootstrap_is_a_connection_of_ones_own() {
        assert_eq!(bootstrap(&[one(0.1, true, 1), one(0.0, false, 0)], true, 0.5), Boot::Take(1));
        assert_eq!(bootstrap(&[one(0.1, true, 1)], true, 0.5), Boot::Open);
        assert_eq!(bootstrap(&[one(0.1, true, 1)], false, 0.5), Boot::Share(Take { index: 0, overflow: false }));
        assert_eq!(bootstrap(&[], true, 0.5), Boot::Open);
        assert_eq!(bootstrap(&[], false, 0.5), Boot::Down);
    }

    fn facts() -> Facts {
        Facts { total: 0, empties: 0, opening: 0, taken: 0, no_empty_for: None, bootstrap: false, may_open: true, may_close: true, min: 1, most: 128 }
    }

    /// A pool with nothing opens its minimum, in either phase.
    #[test]
    fn the_minimum_is_opened_at_once() {
        assert_eq!(plan(&Facts { no_empty_for: Some(Duration::ZERO), ..facts() }), Plan { open: 1, close: 0 });
        assert_eq!(plan(&Facts { bootstrap: true, min: 3, ..facts() }), Plan { open: 3, close: 0 });
        // What is being opened already counts.
        assert_eq!(plan(&Facts { opening: 1, ..facts() }), Plan { open: 0, close: 0 });
    }

    /// In bootstrap no spare is opened beside the requests' own.
    #[test]
    fn bootstrap_opens_no_spare() {
        assert_eq!(plan(&Facts { total: 5, bootstrap: true, no_empty_for: Some(TICK * 5), ..facts() }), Plan { open: 0, close: 0 });
    }

    /// The standing spare is opened only after a whole tick with no
    /// empty connection.
    #[test]
    fn the_spare_waits_a_tick() {
        let busy = Facts { total: 1, ..facts() };
        assert_eq!(plan(&Facts { no_empty_for: Some(Duration::from_millis(10)), ..busy }), Plan { open: 0, close: 0 });
        assert_eq!(plan(&Facts { no_empty_for: Some(TICK), ..busy }), Plan { open: 1, close: 0 });
    }

    /// Empties taken for want of room are replaced at once, as many as
    /// were taken.
    #[test]
    fn what_was_taken_is_kept_ready() {
        let drained = Facts { total: 4, empties: 0, taken: 3, no_empty_for: Some(Duration::ZERO), ..facts() };
        assert_eq!(plan(&drained), Plan { open: 3, close: 0 });
        // Never beyond the most.
        assert_eq!(plan(&Facts { most: 5, ..drained }), Plan { open: 1, close: 0 });
    }

    /// The empties beyond those wanted may be closed, never below the
    /// minimum, and one is always left.
    #[test]
    fn the_surplus_may_be_closed() {
        assert_eq!(plan(&Facts { total: 6, empties: 4, ..facts() }), Plan { open: 0, close: 3 });
        assert_eq!(plan(&Facts { total: 4, empties: 4, min: 3, ..facts() }), Plan { open: 0, close: 1 });
        assert_eq!(plan(&Facts { total: 1, empties: 1, ..facts() }), Plan { open: 0, close: 0 });
    }

    /// A pool that cannot open opens nothing and closes nothing.
    #[test]
    fn a_pool_that_cannot_open_does_neither() {
        let fixed = Facts { total: 6, empties: 5, may_open: false, may_close: false, ..facts() };
        assert_eq!(plan(&fixed), Plan { open: 0, close: 0 });
    }

    /// In its pause a pool opens nothing, but still closes its
    /// surplus.
    #[test]
    fn a_paused_pool_opens_nothing() {
        assert_eq!(plan(&Facts { may_open: false, ..facts() }), Plan { open: 0, close: 0 });
        assert_eq!(plan(&Facts { total: 3, empties: 3, may_open: false, ..facts() }), Plan { open: 0, close: 2 });
    }
}
