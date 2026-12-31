//! A log as it is live: what is written to it, one entry after another,
//! and what the database has not taken yet.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, SubsecRound as _, Utc};
use futures_util::StreamExt as _;
use futures_util::future::BoxFuture;
use futures_util::stream;
use tokio::sync::{Mutex, MutexGuard, OnceCell, oneshot, watch};

use super::{Book, Entry, Error, Prepared, count_on, prepared, put};
use crate::store::Store;

/// How many logs are written at once when all that wait are.
const AT_ONCE: usize = 8;

/// The number an entry is given, once the database has it: what an
/// answer names the ask it is of by.
pub type Place = Arc<OnceCell<u64>>;

/// What is to be kept: an item whole, or one that names an entry before
/// it, made once that one has its number.
pub enum Make<I> {
    /// An item whole.
    Item(I),
    /// An answer to the entry at the place, made of its number.
    Answer(Place, Box<dyn FnOnce(u64) -> I + Send>),
}

/// An item to be kept, and who is told its number.
pub struct New<I> {
    /// The item.
    pub make: Make<I>,
    /// Told the entry's number once the database has it; dropped unsaid
    /// where it never will.
    pub told: Option<oneshot::Sender<u64>>,
}

impl<I> From<I> for New<I> {
    fn from(item: I) -> Self {
        New { make: Make::Item(item), told: None }
    }
}

/// One entry the database has not taken yet.
struct Waiting<I> {
    /// When it was kept, which is before it is written.
    created: DateTime<Utc>,
    /// The item, as it will be written or to be made so.
    what: What<I>,
    /// Its number, once it has one.
    place: Place,
    /// Who is told it.
    told: Option<oneshot::Sender<u64>>,
}

/// The item of an entry that waits.
enum What<I> {
    /// As the database is to have it.
    Prepared(Prepared),
    /// One that names an entry not numbered yet.
    Answer(Place, Box<dyn FnOnce(u64) -> I + Send>),
    /// One that would not serialize: nothing to write.
    Nothing,
}

/// What a log's lock holds: what the database has not taken yet, and
/// where the log stands, `S`.
pub struct Held<B: Book, S> {
    /// Where the log stands: a run's
    /// [`Lifecycle`](crate::containers::lifecycle::Lifecycle); nothing,
    /// for a command log.
    pub state: S,
    waiting: VecDeque<Waiting<<B::Entry as Entry>::Item>>,
    /// The last number the log has given, once it has been read: from
    /// then on this process alone gives them.
    last: Option<u64>,
    /// Whether the owner is deleted: nothing is kept again.
    forgotten: bool,
}

impl<B: Book, S> Held<B, S> {
    /// Whether the log's owner is deleted.
    pub fn forgotten(&self) -> bool {
        self.forgotten
    }
}

/// One log as it is live, an agent's, a tool's or an account's: the one
/// way anything is written to it. The rules:
///
/// 1. **What waits is written first.** To [`keep`](Self::keep) an entry
///    is to put it after every entry that waits, and write them all, in
///    order. So nothing overtakes, and an entry waits only once a write
///    has failed.
/// 2. **A write that fails loses nothing.** The entry it was of and
///    every one after it wait. Whoever kept it waited for the one
///    attempt, and goes on.
/// 3. **Kept when it happened.** An entry's `created` is when it was
///    kept, however much later the database takes it.
/// 4. **Its number is the database's to have, and this log's to give**:
///    one past the last. It is given again at a retry, so a write that
///    landed though it seemed to fail is found there, and not made
///    twice. Until then the entry has none: an answer that names it
///    waits behind it, and is made once it has, and so is whoever is to
///    be told it.
/// 5. **Any log's write that lands has every other log that waits
///    written**: the database is back. See [`Logs`].
/// 6. **The owner deleted, the queue is destroyed.** [`forget`](Self::forget)
///    drops what waits, under the lock, and nothing is kept or written
///    again, by anyone. It is called before the owner's entries are
///    deleted: a write under way ends first, and its entry goes with
///    them; one that comes later finds the log forgotten.
/// 7. **Nothing bounds what waits.**
pub struct Live<B: Book, S> {
    /// Whose log it is.
    book: B,
    /// Taken for the length of one write.
    lock: Mutex<Held<B, S>>,
    /// The `logs_index` of the latest item written since the start,
    /// appended or counted again; `0` before any. What a reader waits
    /// on: sent again on a count, so its readers wake. The sender gone,
    /// the owner deleted, ends every watch.
    pub latest: watch::Sender<u64>,
}

impl<B: Book, S> fmt::Debug for Live<B, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Live({} {})", B::OWNER_TYPE, self.book.owner())
    }
}

impl<B: Book + Send + Sync + 'static, S: Default + Send + 'static> Live<B, S> {
    /// `book`'s log, nothing written since the start.
    pub fn new(book: B) -> Self {
        Live {
            book,
            lock: Mutex::new(Held { state: S::default(), waiting: VecDeque::new(), last: None, forgotten: false }),
            latest: watch::channel(0).0,
        }
    }

    /// `book`'s log, its owner deleted: what a deleted record's writers
    /// get.
    pub fn gone(book: B) -> Self {
        Live {
            book,
            lock: Mutex::new(Held { state: S::default(), waiting: VecDeque::new(), last: None, forgotten: true }),
            latest: watch::channel(0).0,
        }
    }

    /// The log's lock, for one write.
    pub async fn hold(&self) -> MutexGuard<'_, Held<B, S>> {
        self.lock.lock().await
    }

    /// Rules 1 to 5: `new` kept, in order, under the held lock, and one
    /// attempt made to write everything that waits. The place of each,
    /// or `None` where the log is forgotten.
    pub async fn keep<const N: usize>(self: &Arc<Self>, logs: &Logs, held: &mut Held<B, S>, new: [New<<B::Entry as Entry>::Item>; N]) -> Option<[Place; N]> {
        // Rule 6.
        if held.forgotten {
            return None;
        }
        let places = new.map(|new| self.file(held, new));
        self.attempt(logs, held).await;
        Some(places)
    }

    /// [`keep`](Self::keep), for as many as there are.
    pub async fn keep_all(self: &Arc<Self>, logs: &Logs, held: &mut Held<B, S>, new: Vec<New<<B::Entry as Entry>::Item>>) {
        if held.forgotten {
            return;
        }
        for new in new {
            self.file(held, new);
        }
        self.attempt(logs, held).await;
    }

    /// Rule 1: `new` put after everything that waits. Its place.
    fn file(&self, held: &mut Held<B, S>, new: New<<B::Entry as Entry>::Item>) -> Place {
        // To the microsecond, which is what the database keeps.
        let created = Utc::now().trunc_subsecs(6);
        let place = Place::default();
        let what = match new.make {
            Make::Item(item) => What::of::<B>(created, item),
            Make::Answer(place, make) => What::Answer(place, make),
        };
        held.waiting.push_back(Waiting { created, what, place: Arc::clone(&place), told: new.told });
        place
    }

    /// One attempt at everything that waits, and what follows from it:
    /// left waiting, the log is one of those [`Logs`] writes when it
    /// can; written, rule 5.
    async fn attempt(self: &Arc<Self>, logs: &Logs, held: &mut Held<B, S>) {
        match self.write(&logs.store, held).await {
            Ok(()) => {
                logs.written(self.key()).await;
                logs.others();
            }
            Err(_) => logs.waits(self.key(), Arc::clone(self) as Arc<dyn Flush>).await,
        }
    }

    /// Everything that waits written, in order, until one will not be.
    async fn write(&self, store: &Store, held: &mut Held<B, S>) -> Result<(), Error> {
        if held.waiting.is_empty() {
            return Ok(());
        }
        let mut conn = store.logs().await?;
        // Rule 4.
        let mut last = match held.last {
            Some(last) => last,
            None => count_on(&mut conn, self.book).await?,
        };
        held.last = Some(last);
        while let Some(next) = held.waiting.front_mut() {
            // Rule 4: an answer is behind its ask, which has its number
            // by now.
            if let What::Answer(ask, _) = &next.what {
                let ask = ask.get().copied();
                if let What::Answer(_, make) = std::mem::replace(&mut next.what, What::Nothing)
                    && let Some(ask) = ask
                {
                    next.what = What::of::<B>(next.created, make(ask));
                }
            }
            // An owner no longer on record has nothing kept: it is
            // deleted, and this log is about to be forgotten.
            if let What::Prepared(item) = &next.what
                && let Some(index) = put(&mut conn, self.book, last, next.created, item).await?
            {
                last = last.max(index);
                held.last = Some(last);
                let _ = next.place.set(index);
                if let Some(told) = next.told.take() {
                    let _ = told.send(index);
                }
                self.latest.send_replace(index);
            }
            held.waiting.pop_front();
        }
        Ok(())
    }

    /// Everything that waits written now, or why it could not be: for a
    /// reader that needs all of the log.
    pub async fn flush(self: &Arc<Self>, logs: &Logs) -> Result<(), Error> {
        let mut held = self.hold().await;
        let written = self.write(&logs.store, &mut held).await;
        if written.is_ok() {
            logs.written(self.key()).await;
        }
        written
    }

    /// Rule 6: the owner is deleted.
    pub async fn forget(&self, logs: &Logs) {
        let mut held = self.hold().await;
        held.forgotten = true;
        held.waiting.clear();
        held.state = S::default();
        logs.written(self.key()).await;
    }

    /// What [`Logs`] knows the log by: whose it is.
    fn key(&self) -> (&'static str, i64) {
        (B::OWNER_TYPE, self.book.owner())
    }
}

impl<I> What<I> {
    /// `item`, kept at `created`, as the database is to have it.
    fn of<B: Book>(created: DateTime<Utc>, item: I) -> Self
    where
        B::Entry: Entry<Item = I>,
    {
        prepared::<B>(created, item).map_or(What::Nothing, What::Prepared)
    }
}

/// A log that waits, whosever it is.
trait Flush: Send + Sync {
    /// Everything that waits in it written, as far as it goes.
    fn flush(self: Arc<Self>, logs: Logs) -> BoxFuture<'static, ()>;
}

impl<B: Book + Send + Sync + 'static, S: Default + Send + 'static> Flush for Live<B, S> {
    fn flush(self: Arc<Self>, logs: Logs) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            let _ = Live::flush(&self, &logs).await;
        })
    }
}

/// What every log is written through: the database, and which logs
/// wait on it. The rules:
///
/// 1. **A log is here exactly while something waits in it**, put here
///    and taken out under its own lock.
/// 2. **They are all written once any log's write lands**, on a task of
///    its own, one such pass at a time, and [`flush`](Self::flush) is
///    the same pass, waited for: what a civilization that stops does
///    last. A log that still will not be written stays here.
#[derive(Clone)]
pub struct Logs {
    store: Store,
    waiting: Arc<Mutex<HashMap<(&'static str, i64), Arc<dyn Flush>>>>,
    /// Taken for the length of a pass.
    passing: Arc<Mutex<()>>,
}

impl fmt::Debug for Logs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Logs")
    }
}

impl Logs {
    /// The logs of `store`, none waiting.
    pub fn new(store: Store) -> Self {
        Logs { store, waiting: Arc::default(), passing: Arc::default() }
    }

    /// Rule 1.
    async fn waits(&self, key: (&'static str, i64), log: Arc<dyn Flush>) {
        self.waiting.lock().await.insert(key, log);
    }

    /// Rule 1.
    async fn written(&self, key: (&'static str, i64)) {
        self.waiting.lock().await.remove(&key);
    }

    /// Rule 2: a write landed. Nothing waits for the pass, and one
    /// under way is let be: what lands after it begins another.
    fn others(&self) {
        let Ok(passing) = Arc::clone(&self.passing).try_lock_owned() else {
            return;
        };
        // Looked at without waiting: held, a log is being put here or
        // taken out, and the next write that lands looks again.
        if self.waiting.try_lock().is_ok_and(|waiting| waiting.is_empty()) {
            return;
        }
        let logs = self.clone();
        tokio::spawn(async move {
            logs.pass().await;
            drop(passing);
        });
    }

    /// Rule 2: every log that waits written, as far as it goes.
    pub async fn flush(&self) {
        let _passing = self.passing.lock().await;
        self.pass().await;
    }

    async fn pass(&self) {
        let waiting: Vec<Arc<dyn Flush>> = self.waiting.lock().await.values().cloned().collect();
        stream::iter(waiting).for_each_concurrent(AT_ONCE, |log| log.flush(self.clone())).await;
    }
}
