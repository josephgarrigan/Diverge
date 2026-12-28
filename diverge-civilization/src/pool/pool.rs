//! One peer's connections.

use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use diverge_sdk::wire::client::handle::Handle;
use tokio::sync::{Mutex, Notify, oneshot, watch};

use super::choose::{self, Boot, Facts, Seen, Take};
use super::{HALF_LIFE, IDLE, PAUSE, Picked, Picks, Rates, WINDOW};
use crate::config::Connections;

/// A number drawn uniformly from `0` up to `1`: what a pick's weighted
/// draw falls on — see [`regular`](choose::regular).
fn draw() -> f64 {
    rand::random_range(0.0..1.0)
}

/// The connection opened for a request, once it has joined: `None`
/// where its open failed. Never resolves for a request that has none
/// on its way.
async fn arrived(own: &mut Option<oneshot::Receiver<Result<Picked, String>>>) -> Option<Picked> {
    match own {
        Some(waiting) => waiting.await.ok().and_then(Result::ok),
        None => std::future::pending().await,
    }
}

/// Resolves when the window that closes at `closes` does: never, for
/// a pool whose window has not begun.
async fn closed(closes: Option<Instant>) {
    match closes {
        Some(closes) => tokio::time::sleep_until(closes.into()).await,
        None => std::future::pending().await,
    }
}

/// One connection handed to a pool: past its handshake, and past
/// whatever else its peer asks of a connection before it is used.
pub struct Opened<T> {
    /// The connection's handle.
    pub handle: Handle,
    /// The rest of the connection's life: its reader, run to its end.
    /// The pool drives it on a task of its own, and its end is the
    /// connection leaving the pool.
    pub reading: Pin<Box<dyn Future<Output = ()> + Send>>,
    /// What the pool's owner keeps of the connection.
    pub carries: T,
    /// The era the connection was made in: [`Pool::era`], as whoever
    /// made it read it when it made the connection its peer's own.
    pub era: u64,
}

/// What a pool's owner keeps of each of its connections, and whether
/// two of them may be one peer's.
pub trait Carries: Send + Sync + 'static {
    /// Whether a connection carrying this may join a pool that has one
    /// carrying `other`: why not, where it may not. Every connection
    /// of a pool is its one peer, so what must be the same of all of
    /// them is checked here, as each joins.
    fn agrees(&self, other: &Self) -> Result<(), String>;
}

/// How a pool opens a connection to its peer: the dial, the handshake,
/// and whatever else makes the connection one to use. A pool with none
/// opens nothing: its connections are its peer's to make.
pub trait Opener<T>: Send + Sync + 'static {
    /// One connection for `pool`, or why not, in a sentence. The era
    /// it is made in is read off `pool`, at the moment the connection
    /// is made its peer's own.
    fn open<'a>(&'a self, pool: &'a Arc<Pool<T>>) -> Pin<Box<dyn Future<Output = Result<Opened<T>, String>> + Send + 'a>>;

    /// Whether a connection this opened, carrying `carries`, is still
    /// one it would open now: asked as the connection enters the
    /// pool, under the pool's lock. One that is not is closed, and
    /// the open made again. Yes, for an opener whose connections do
    /// not go out of date.
    fn current(&self, _carries: &T) -> bool {
        true
    }
}

/// Why a request was given no connection: the peer is down, in these
/// words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Down(pub String);

impl fmt::Display for Down {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Down {}

/// The connections the civilization keeps to one peer, by the rules of
/// [`pool`](super).
pub struct Pool<T> {
    /// The civilization's settings: the fewest, the most, and the targets.
    pub(super) settings: Connections,
    /// How a connection is opened; `None` for a peer that opens its
    /// own.
    pub(super) opener: Option<Arc<dyn Opener<T>>>,
    /// Everything that changes, under the pool's one lock. Never held
    /// across anything that waits on the network.
    pub(super) state: Mutex<State<T>>,
    /// How the pool stands: what its owner watches.
    pub(super) standing: watch::Sender<Standing>,
    /// Wakes the maintainer between its ticks.
    pub(super) stir: Notify,
    /// How many times the pool has been left with no connection: its
    /// era. Changed only under the pool's lock, and read without it.
    era: AtomicU64,
    /// Turned whenever anything a waiting pick decides by may have
    /// changed — a connection joined or left, an open ended, the pool
    /// was tended or closed — under the pool's lock: what a pick that
    /// waits is woken by.
    waking: watch::Sender<u64>,
}

/// How a pool stands, as its owner watches it: told whenever any of
/// it changes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Standing {
    /// How many connections it has.
    pub connections: usize,
    /// Its era: see [`Pool::era`].
    pub era: u64,
    /// Why it has no connection, or opens none: why its last open
    /// failed or its last connection was lost, or why its owner has
    /// it open nothing. Nothing, while it has a connection.
    pub failure: Option<String>,
    /// Whether it is closed, for good.
    pub closed: bool,
}

/// What a pool keeps under its lock.
pub(super) struct State<T> {
    /// Its connections.
    pub entries: Vec<Entry<T>>,
    /// How many opens are under way.
    pub opening: usize,
    /// The next connection's number: never given twice.
    next: u64,
    /// The next pick's turn: what tells which connection was picked
    /// longest ago.
    turn: u64,
    /// When the pool's first connection, of those it has now, joined:
    /// `None` while it has none. The window is measured from it.
    first: Option<Instant>,
    /// Until when the pool opens nothing: its pause.
    paused: Option<Instant>,
    /// Why the last open failed, or a connection was lost at once:
    /// what a request is told while the pool is down.
    failure: Option<String>,
    /// Why the pool is to open nothing at all, where its owner said
    /// so.
    blocked: Option<String>,
    /// When each empty connection was taken for want of room, since
    /// the pool locked in.
    pub taken: VecDeque<Instant>,
    /// Since when the pool has had no empty connection.
    pub no_empty_since: Option<Instant>,
    /// When the rates were last sampled.
    pub sampled: Instant,
    /// Whether the pool is closed, for good.
    pub closed: bool,
}

/// One connection of a pool.
pub(super) struct Entry<T> {
    /// Its number.
    pub number: u64,
    /// Its handle.
    pub handle: Handle,
    /// What the owner keeps of it.
    pub carries: Arc<T>,
    /// The picks out for it.
    pub picks: Arc<Picks>,
    /// When it joined.
    joined: Instant,
    /// What it is carrying.
    pub rates: Rates,
    /// When it was last picked, by turn.
    turn: u64,
    /// The frames it had taken in when it was last handed a request,
    /// until it takes in another: while this stands, it is passed
    /// over.
    pub handed: Option<u64>,
    /// Since when it has been empty, as the maintainer saw it.
    pub empty_since: Option<Instant>,
    /// Whether it is retired: picked only as a last resort, and closed
    /// once it is empty.
    pub retiring: bool,
}

impl<T> Entry<T> {
    /// Whether anything is open on the connection, or was just picked
    /// for it: read off the wire's own count and the picks out, with
    /// nothing waited for.
    pub fn in_use(&self) -> bool {
        self.handle.open_scopes() > 0 || self.picks.out() > 0
    }

    /// The connection as a choice sees it now.
    fn seen(&mut self, settings: &Connections) -> Seen {
        // Passed over only until a frame comes in.
        if self.handed.is_some_and(|at| self.handle.traffic().frames_in != at) {
            self.handed = None;
        }
        Seen {
            load: self.rates.load(settings),
            in_use: self.in_use(),
            passed: self.handed.is_some(),
            retiring: self.retiring,
            turn: self.turn,
        }
    }
}

impl<T> State<T> {
    /// Whether the pool is in bootstrap at `now`: it has no
    /// connection, or its first joined less than [`WINDOW`] ago.
    pub fn bootstrap(&self, now: Instant) -> bool {
        self.first.is_none_or(|first| now.duration_since(first) < WINDOW)
    }

    /// Whether the pool may open a connection at `now`: not closed,
    /// not told to open nothing, and not in its pause.
    pub fn may_open(&self, now: Instant) -> bool {
        !self.closed && self.blocked.is_none() && self.paused.is_none_or(|until| now >= until)
    }

    /// Every connection as a choice sees it.
    fn seen(&mut self, settings: &Connections) -> Vec<Seen> {
        self.entries.iter_mut().map(|entry| entry.seen(settings)).collect()
    }

    /// The connection at `take.index`, picked: its turn taken, the
    /// frames it has taken in noted, and — an empty one taken for want
    /// of room, once locked in — counted.
    fn take(&mut self, take: Take, now: Instant) -> Picked {
        self.turn += 1;
        if take.overflow {
            self.taken.push_back(now);
        }
        let turn = self.turn;
        let entry = &mut self.entries[take.index];
        entry.turn = turn;
        entry.handed = Some(entry.handle.traffic().frames_in);
        entry.empty_since = None;
        Picked::of(entry.handle.clone(), entry.number, &entry.picks)
    }

    /// Why the pool has no connection, or opens none.
    fn why(&self) -> Option<String> {
        self.blocked.clone().or_else(|| self.failure.clone())
    }

    /// Why a request gets no connection now.
    fn down(&self) -> Down {
        Down(self.why().unwrap_or_else(|| "no connection to it is open".to_string()))
    }

    /// The pool's pause begun at `now`, for `why`.
    fn pause(&mut self, now: Instant, why: String) {
        self.paused = Some(now + PAUSE);
        self.failure = Some(why);
    }
}

impl<T: Carries> Pool<T> {
    /// A pool with no connection, in bootstrap, its maintainer
    /// started: with an `opener` it opens its fewest at once and keeps
    /// to the rules from there; with none it waits to be given
    /// connections — [`join`](Self::join).
    pub fn new(settings: Connections, opener: Option<Arc<dyn Opener<T>>>) -> Arc<Pool<T>> {
        let pool = Arc::new(Pool {
            settings,
            opener,
            state: Mutex::new(State {
                entries: Vec::new(),
                opening: 0,
                next: 0,
                turn: 0,
                first: None,
                paused: None,
                failure: None,
                blocked: None,
                taken: VecDeque::new(),
                no_empty_since: None,
                sampled: Instant::now(),
                closed: false,
            }),
            standing: watch::channel(Standing::default()).0,
            stir: Notify::new(),
            era: AtomicU64::new(0),
            waking: watch::channel(0).0,
        });
        tokio::spawn(super::maintain::maintain(Arc::clone(&pool)));
        pool
    }

    /// A connection for one request: see [`Picked`]. The rules are
    /// [`regular`](choose::regular)'s once the pool has locked in, and
    /// [`bootstrap`](choose::bootstrap)'s before:
    ///
    /// 1. **Locked in, it never waits.** A connection that exists is
    ///    answered at once, and none is opened for the request.
    /// 2. **In bootstrap, the request's own connection is waited
    ///    for**: opened on a task of the pool's own, so a request
    ///    given up meanwhile leaves the connection to the pool. One
    ///    is opened for a request once, and never again.
    /// 3. **What it waits by is read again whenever the pool
    ///    changes.** An empty connection that joins meanwhile is
    ///    taken, and the request's own left to the pool; a window
    ///    that closes is the request sharing what there is, by rule
    ///    1; a pool that is closed is the request told so.
    /// 4. **A request waits for the opens under way only where the
    ///    pool is at its most**: none may be opened for it for that
    ///    reason alone, every one of them still being made and there
    ///    being nothing to share. It shares the first to join.
    /// 5. **Down is said at once**, with why, in every other case of
    ///    no connection: the pool is in its pause, or told to open
    ///    nothing, or opens none; or the request's own open failed.
    pub async fn pick(self: &Arc<Self>) -> Result<Picked, Down> {
        let mut waking = self.waking.subscribe();
        // The request's own connection, while it is on its way, and
        // whether one was ever opened for it.
        let mut own: Option<oneshot::Receiver<Result<Picked, String>>> = None;
        let mut asked = false;
        loop {
            let closes = {
                let mut state = self.state.lock().await;
                // Read under the lock, where every change is made: one
                // made after this is one the wait below hears.
                waking.borrow_and_update();
                if state.closed {
                    return Err(Down("the connections to it were closed".to_string()));
                }
                let now = Instant::now();
                let seen = state.seen(&self.settings);
                // Rule 1.
                if !state.bootstrap(now) {
                    return match choose::regular(&seen, draw()) {
                        // One that waited in bootstrap is counted as no
                        // want of room.
                        Some(take) => Ok(state.take(Take { overflow: take.overflow && !asked, ..take }, now)),
                        None => Err(state.down()),
                    };
                }
                let may_open = !asked && self.opener.is_some() && state.may_open(now) && state.entries.len() + state.opening < self.most();
                match choose::bootstrap(&seen, may_open, draw()) {
                    // Rule 3, and bootstrap's own rule 1.
                    Boot::Take(index) => return Ok(state.take(Take { index, overflow: false }, now)),
                    // Rule 2.
                    Boot::Open => {
                        state.opening += 1;
                        let (wanted, waiting) = oneshot::channel();
                        self.open(Some(wanted));
                        own = Some(waiting);
                        asked = true;
                    }
                    // None can be opened for it: shared, unless its
                    // own is on its way still.
                    Boot::Share(take) => {
                        if own.is_none() {
                            return Ok(state.take(take, now));
                        }
                    }
                    // Rules 4 and 5.
                    Boot::Down => {
                        let at_most = !asked && self.opener.is_some() && state.may_open(now) && state.opening > 0;
                        if own.is_none() && !at_most {
                            return Err(state.down());
                        }
                    }
                }
                // The window as it stands: none while the pool has no
                // connection.
                state.first.map(|first| first + WINDOW)
            };
            tokio::select! {
                opened = arrived(&mut own) => {
                    own = None;
                    if let Some(picked) = opened {
                        return Ok(picked);
                    }
                }
                () = closed(closes) => {}
                changed = waking.changed() => {
                    if changed.is_err() {
                        return Err(Down("the connections to it were closed".to_string()));
                    }
                }
            }
        }
    }

    /// The most connections the pool opens.
    pub(super) fn most(&self) -> usize {
        self.settings.most().get() as usize
    }

    /// The connection numbered `number`, lent as [`pick`](Self::pick)
    /// lends one, where it is still the pool's, retired or not: what a
    /// use that must follow another on the one connection asks for.
    /// `None` where it has left, or the pool is closed. It never waits,
    /// and opens nothing.
    pub async fn pick_number(&self, number: u64) -> Option<Picked> {
        let mut state = self.state.lock().await;
        if state.closed {
            return None;
        }
        let index = state.entries.iter().position(|entry| entry.number == number)?;
        Some(state.take(Take { index, overflow: false }, Instant::now()))
    }

    /// The pool's era: how many times it has been left with no
    /// connection. Rule 8 of [`pool`](super).
    pub fn era(&self) -> u64 {
        self.era.load(Ordering::Relaxed)
    }

    /// The pool was left with no connection, if it was: its era over,
    /// and it in bootstrap again, its window measured from its next
    /// first connection. `why` is what is said of why it has none:
    /// that its connections ended, or that the pool closed them.
    fn emptied(&self, state: &mut State<T>, why: &str) {
        if state.entries.is_empty() && state.first.take().is_some() {
            self.era.fetch_add(1, Ordering::Relaxed);
            state.taken.clear();
            state.no_empty_since = None;
            // Whatever failed while it had connections is said no
            // more: why it has none is this.
            state.failure = Some(why.to_string());
        }
    }

    /// One open, on a task of the pool's own, already counted in
    /// `opening` by whoever asked: the connection joins the pool, and
    /// is handed to `wanted` picked where a request waits for it. The
    /// rules:
    ///
    /// 1. **A failed open begins the pool's pause**, and so does a
    ///    connection that does not agree with those there.
    /// 2. **A connection made in an era that is over is closed, and
    ///    the open made again**: the pool was left with none while it
    ///    was made, and it is none of the new era's. So is one its
    ///    opener would open no more — see [`Opener::current`]. Made
    ///    again only where the pool may open one now: in its pause,
    ///    or told to open nothing, the open ends there, failed, and
    ///    begins no pause of its own. An open that fails after the
    ///    era it began in ended is taken the same way: the era's end
    ///    may be why it failed.
    /// 3. **A pool closed meanwhile takes nothing**: the connection is
    ///    closed.
    pub(super) fn open(self: &Arc<Self>, wanted: Option<oneshot::Sender<Result<Picked, String>>>) {
        let pool = Arc::clone(self);
        tokio::spawn(async move {
            let outcome = loop {
                let began = pool.era();
                let opened = match &pool.opener {
                    Some(opener) => opener.open(&pool).await,
                    None => Err("the pool opens no connection".to_string()),
                };
                let mut state = pool.state.lock().await;
                let outcome = match opened {
                    // Rule 3.
                    Ok(opened) if state.closed => {
                        opened.handle.close();
                        Err("the connections to it were closed".to_string())
                    }
                    // Rule 2.
                    Ok(opened) if opened.era != pool.era() || pool.opener.as_ref().is_some_and(|opener| !opener.current(&opened.carries)) => {
                        opened.handle.close();
                        if state.may_open(Instant::now()) {
                            drop(state);
                            continue;
                        }
                        Err("every other connection to it was lost while this one was made".to_string())
                    }
                    Ok(opened) => match pool.enter(&mut state, opened) {
                        // Picked only for a request that waits: one
                        // opened for nobody joins empty.
                        Ok(index) => Ok(wanted.is_some().then(|| {
                            let entry = &state.entries[index];
                            Picked::of(entry.handle.clone(), entry.number, &entry.picks)
                        })),
                        // Rule 1.
                        Err(why) => {
                            state.pause(Instant::now(), why.clone());
                            Err(why)
                        }
                    },
                    // Rule 2, for one that failed: an era that ended
                    // while it was made may be why — its peer answers
                    // an era that is over as stale — so it begins no
                    // pause, and is made again where the pool may.
                    Err(why) if !state.closed && pool.era() != began => {
                        if state.may_open(Instant::now()) {
                            drop(state);
                            continue;
                        }
                        Err(why)
                    }
                    // Rule 1.
                    Err(why) => {
                        state.pause(Instant::now(), why.clone());
                        Err(why)
                    }
                };
                state.opening = state.opening.saturating_sub(1);
                pool.told(&state);
                break outcome;
            };
            // A request that gave up lets its pick go: the connection
            // is the pool's all the same.
            if let Some(wanted) = wanted {
                let _ = wanted.send(match outcome {
                    Ok(Some(picked)) => Ok(picked),
                    Ok(None) => Err("the connection joined with no pick made".to_string()),
                    Err(why) => Err(why),
                });
            }
        });
    }

    /// A connection its peer opened, given to the pool: what a
    /// connection the civilization accepted joins by. Its number, or why it
    /// was not entered, the connection closed: the pool is closed, the
    /// era the connection was made in is over, or it does not agree
    /// with the connections there.
    pub async fn join(self: &Arc<Self>, opened: Opened<T>) -> Result<u64, String> {
        let mut state = self.state.lock().await;
        if state.closed {
            opened.handle.close();
            return Err("the connections to it were closed".to_string());
        }
        if opened.era != self.era() {
            opened.handle.close();
            return Err("every other connection to it was lost while this one was made".to_string());
        }
        let index = self.enter(&mut state, opened)?;
        let number = state.entries[index].number;
        self.told(&state);
        Ok(number)
    }

    /// `opened` entered among the pool's connections, its reader
    /// driven from now on a task of the pool's own, whose end is the
    /// connection leaving. Where it is in the pool's list; or why it
    /// is not entered, and closed: it does not agree with a connection
    /// there — see [`Carries`].
    fn enter(self: &Arc<Self>, state: &mut State<T>, opened: Opened<T>) -> Result<usize, String> {
        if let Some(why) = state.entries.iter().find_map(|entry| opened.carries.agrees(&entry.carries).err()) {
            opened.handle.close();
            return Err(why);
        }
        let now = Instant::now();
        state.next += 1;
        let number = state.next;
        state.first.get_or_insert(now);
        // Why it had none is said no more.
        state.failure = None;
        state.entries.push(Entry {
            number,
            rates: Rates::new(opened.handle.traffic()),
            handle: opened.handle,
            carries: Arc::new(opened.carries),
            picks: Arc::new(Picks::default()),
            joined: now,
            turn: 0,
            handed: None,
            empty_since: Some(now),
            retiring: false,
        });
        let (pool, reading) = (Arc::clone(self), opened.reading);
        tokio::spawn(async move {
            reading.await;
            pool.left(number).await;
        });
        Ok(state.entries.len() - 1)
    }

    /// The connection numbered `number` ended: it leaves the pool.
    /// The rules:
    ///
    /// 1. **Only one still in the pool.** A connection the pool closed
    ///    itself left when it was closed, and its end changes nothing.
    /// 2. **Lost at once, the pool pauses.** A connection that ended
    ///    sooner than the pause after it joined is not opened again in
    ///    a loop: the pool opens nothing for the pause.
    /// 3. **At none, the pool's era is over**: it is in bootstrap
    ///    again, and its window is measured from its next first
    ///    connection.
    async fn left(self: &Arc<Self>, number: u64) {
        let mut state = self.state.lock().await;
        // Rule 1.
        let Some(index) = state.entries.iter().position(|entry| entry.number == number) else {
            return;
        };
        let entry = state.entries.remove(index);
        entry.handle.close();
        let now = Instant::now();
        // Rule 3.
        self.emptied(&mut state, "the connection ended");
        // Rule 2, after rule 3: why the pool has none is then this.
        if now.duration_since(entry.joined) < PAUSE {
            state.pause(now, "the connection ended as soon as it was made".to_string());
        }
        self.told(&state);
    }

    /// The owner told how the pool stands, where that changed, and
    /// every pick that waits woken to decide again.
    fn say(&self, state: &State<T>) {
        let failure = if state.entries.is_empty() { state.why() } else { None };
        let now = Standing { connections: state.entries.len(), era: self.era(), failure, closed: state.closed };
        self.waking.send_modify(|turn| *turn = turn.wrapping_add(1));
        self.standing.send_if_modified(|told| {
            let changed = *told != now;
            if changed {
                *told = now;
            }
            changed
        });
    }

    /// The owner told how the pool stands, where that changed, and
    /// the maintainer woken.
    pub(super) fn told(&self, state: &State<T>) {
        self.say(state);
        self.stir.notify_one();
    }

    /// How the pool stands, from now on.
    pub fn standing(&self) -> watch::Receiver<Standing> {
        self.standing.subscribe()
    }

    /// How many connections the pool has now.
    pub fn size(&self) -> usize {
        self.standing.borrow().connections
    }

    /// Why the pool has no connection, or opens none: what its owner
    /// reports while it has none.
    pub fn failure(&self) -> Option<String> {
        self.standing.borrow().failure.clone()
    }

    /// What the owner keeps of each connection, by its number.
    pub async fn carried(&self) -> Vec<(u64, Arc<T>)> {
        self.state.lock().await.entries.iter().map(|entry| (entry.number, Arc::clone(&entry.carries))).collect()
    }

    /// What the owner keeps of one of the pool's connections, if it
    /// has any: what every one of them agrees on is read off it.
    pub async fn first(&self) -> Option<Arc<T>> {
        self.state.lock().await.entries.first().map(|entry| Arc::clone(&entry.carries))
    }

    /// The same, with the era it is read in: the two in one step, so
    /// that what is read is that era's.
    pub async fn first_in_era(&self) -> Option<(u64, Arc<T>)> {
        let state = self.state.lock().await;
        state.entries.first().map(|entry| (self.era(), Arc::clone(&entry.carries)))
    }

    /// Whether the pool is closed, for good.
    pub fn is_closed(&self) -> bool {
        self.standing.borrow().closed
    }

    /// The pool opens nothing from now on, for `why`, until
    /// [`unblock`](Self::unblock): what a peer that is there and not
    /// to be used is held by. What is open stays open.
    pub async fn block(&self, why: String) {
        let mut state = self.state.lock().await;
        state.blocked = Some(why);
        self.say(&state);
    }

    /// The pool opens connections again.
    pub async fn unblock(&self) {
        let mut state = self.state.lock().await;
        state.blocked = None;
        self.told(&state);
    }

    /// Every connection `gone` picks out, by its number and what the
    /// owner keeps of it, closed now, whatever is open on it: their
    /// numbers.
    pub async fn close_where(&self, gone: impl Fn(u64, &T) -> bool) -> Vec<u64> {
        let mut state = self.state.lock().await;
        let (closed, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut state.entries).into_iter().partition(|entry| gone(entry.number, &entry.carries));
        state.entries = kept;
        self.emptied(&mut state, "its connections were closed");
        self.told(&state);
        drop(state);
        closed
            .into_iter()
            .map(|entry| {
                entry.handle.close();
                entry.number
            })
            .collect()
    }

    /// Every connection `old` picks out, retired: picked from now on
    /// only where nothing else is there, and closed once it is empty.
    /// Until then it counts toward the most the pool has, and is
    /// closed sooner where that leaves no room for the fewest.
    pub async fn retire_where(&self, old: impl Fn(&T) -> bool) {
        let mut state = self.state.lock().await;
        for entry in state.entries.iter_mut().filter(|entry| old(&entry.carries)) {
            entry.retiring = true;
        }
        self.told(&state);
    }

    /// The pool closed, for good: every connection closed, whatever is
    /// open on it, nothing opened again, and its maintainer ended. A
    /// request that asks from now on is told it is down.
    pub async fn close(&self) {
        let mut state = self.state.lock().await;
        state.closed = true;
        let closed = std::mem::take(&mut state.entries);
        self.emptied(&mut state, "its connections were closed");
        self.told(&state);
        drop(state);
        for entry in closed {
            entry.handle.close();
        }
    }

    /// What the maintainer does at each tick: see
    /// [`maintain`](super::maintain::maintain). Whether the pool is
    /// closed, and the maintainer done.
    pub(super) async fn tend(self: &Arc<Self>) -> bool {
        let mut closing = Vec::new();
        let opens = {
            let mut state = self.state.lock().await;
            if state.closed {
                return true;
            }
            let now = Instant::now();
            let elapsed = now.duration_since(state.sampled);
            state.sampled = now;
            for entry in &mut state.entries {
                let traffic = entry.handle.traffic();
                entry.rates.sample(traffic, elapsed);
                if entry.handed.is_some_and(|at| traffic.frames_in != at) {
                    entry.handed = None;
                }
                if entry.in_use() {
                    entry.empty_since = None;
                } else {
                    entry.empty_since.get_or_insert(now);
                }
            }
            // A retired connection is closed as soon as it is empty.
            let (retired, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut state.entries).into_iter().partition(|entry| entry.retiring && entry.empty_since.is_some());
            state.entries = kept;
            closing.extend(retired);
            while state.taken.front().is_some_and(|at| now.duration_since(*at) > HALF_LIFE) {
                state.taken.pop_front();
            }
            // A retired connection still in use counts toward the
            // most, so the pool is never more than that. Where those
            // leave no room for the fewest, the longest retired are
            // closed now, whatever is open on them: what was on one
            // ends as on a connection lost, and is opened again on a
            // connection that is current.
            let min = self.settings.min.get() as usize;
            let retiring = state.entries.iter().filter(|entry| entry.retiring).count();
            let mut room = self.most().saturating_sub(retiring);
            if self.opener.is_some() {
                while room < min {
                    let Some(index) = state.entries.iter().position(|entry| entry.retiring) else {
                        break;
                    };
                    closing.push(state.entries.remove(index));
                    room += 1;
                }
            }
            let total = state.entries.iter().filter(|entry| !entry.retiring).count();
            let empties = state.entries.iter().filter(|entry| !entry.retiring && entry.empty_since.is_some()).count();
            // Only a pool that has connections, every one in use, has
            // been without an empty one: one with none is opening its
            // fewest, and no spare beside them.
            if total > 0 && empties == 0 {
                state.no_empty_since.get_or_insert(now);
            } else {
                state.no_empty_since = None;
            }
            let plan = choose::plan(&Facts {
                total,
                empties,
                opening: state.opening,
                taken: state.taken.len(),
                no_empty_for: state.no_empty_since.map(|since| now.duration_since(since)),
                bootstrap: state.bootstrap(now),
                may_open: self.opener.is_some() && state.may_open(now),
                may_close: self.opener.is_some(),
                min,
                most: room,
            });
            // The surplus: of those empty long enough, the longest
            // empty first. Chosen and taken out in this one step, so
            // nothing picks one that is being closed.
            if plan.close > 0 {
                let mut idle: Vec<(Instant, u64)> = state
                    .entries
                    .iter()
                    .filter(|entry| !entry.retiring && !entry.in_use())
                    .filter_map(|entry| entry.empty_since.filter(|since| now.duration_since(*since) >= IDLE).map(|since| (since, entry.number)))
                    .collect();
                idle.sort();
                for (_, number) in idle.into_iter().take(plan.close) {
                    if let Some(index) = state.entries.iter().position(|entry| entry.number == number) {
                        closing.push(state.entries.remove(index));
                    }
                }
            }
            self.emptied(&mut state, "its connections were closed, to be opened again");
            state.opening += plan.open;
            self.say(&state);
            plan.open
        };
        for entry in closing {
            entry.handle.close();
        }
        for _ in 0..opens {
            self.open(None);
        }
        false
    }
}
