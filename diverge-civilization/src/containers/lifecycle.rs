//! A run's life on its log: the one writer of `deployed`, `active`,
//! `inactive`, `undeployed` and the interrupted answers, for agents
//! and tools alike.
//!
//! Every run's log — an agent's, a tool's — is live as one [`RunLog`],
//! and its lock holds where the log stands: a [`Lifecycle`]. Every
//! append to a run's log, a chunk or an error as much as a lifecycle
//! item, is made under that lock, and the lifecycle items are written
//! only here, against what it holds. The rules:
//!
//! 1. **Deployed only from undeployed.** [`deployed`] keeps
//!    `deployed` only when the log stands undeployed, and the log
//!    then stands deployed under the run's `epoch` — a number fresh
//!    from the civilization for every run. A log still standing deployed
//!    under another run, whose end was never kept, is closed first as
//!    rule 4 closes one, with no reason. Where a log stands is held
//!    in memory, and a civilization just started holds every log
//!    undeployed: a run whose civilization ended without stopping is closed
//!    in its log before that, at the start, by
//!    [`integrity`](crate::integrity), so the log is undeployed in
//!    the database as well.
//! 2. **Active and inactive only while deployed, only on a change.**
//!    [`active`] keeps `active` or `inactive` only while the log stands
//!    deployed under the caller's epoch, and only when it changes what
//!    the log holds. Whether the run works is looked at under the lock,
//!    so whichever of two that tell the log is later, it holds what is
//!    so by then. A run that is not the one deployed writes nothing:
//!    no `active` before `deployed`, and none from an old run.
//! 3. **Asks open and close the work.** [`begin`] keeps an ask only
//!    while the log stands deployed under the caller's epoch, after
//!    `active` when none was open, and holds it open; it is not kept
//!    otherwise: the run has ended under it. [`end`] keeps the ask's
//!    answer only while that run is deployed and the ask open, closes
//!    it, and keeps `inactive` after the answer that leaves none open.
//!    An answer that is the run going down — [`Answer::Interrupted`] —
//!    keeps nothing and leaves the ask open, for rule 4 to close.
//! 3a. **Unless the run lives on.** An ask answered
//!    [`Answer::Interrupted`] is marked interrupted. Once the run is
//!    proven alive after all — a later ask of it answered and kept by
//!    [`end`] — every ask so marked is
//!    answered as interrupted, in the order they were asked, and
//!    closed, before anything else is kept: a run that survives holds
//!    no ask open for good.
//! 4. **Undeployed closes everything, once.** [`undeployed`] keeps,
//!    only while the log stands deployed under the caller's epoch and
//!    in this order: each ask still open answered as interrupted, in
//!    the order they were asked; `inactive`, when the log holds the
//!    run active; then `undeployed`, with the run's reason and
//!    `interrupted` true exactly when the run was active. The log then
//!    stands undeployed, and nothing of that epoch is ever kept again:
//!    no `inactive` after `undeployed`.
//! 5. **Forgotten.** Its record deleted, the log is
//!    [forgotten](crate::logs::Live::forget), what waited in it dropped,
//!    and nothing is kept on it again, by anyone.
//! 6. **Uncancellable.** Every write here runs in a task of its own,
//!    holding the lock for its whole length, and is waited for: a
//!    caller cancelled midway — a task aborted at a run's end, a
//!    caller gone — leaves neither an entry unsaid to the watchers nor
//!    the log half moved.
//! 7. **A failed write is only late.** What the database will not take
//!    waits in the log's queue, in its order, with all that comes after
//!    it — see [`Live`](crate::logs::Live) — and fails nothing it
//!    records. The state moves as it is kept, not as it is written, so
//!    what is written in the end is what these rules say, whole.
//!
//! So an ask is answered in the stretch it was asked in, and in no
//! other: `inactive` is kept once none is open, and nothing is kept
//! `undeployed` with one open. A civilization that ends with entries
//! waiting leaves the log cut short where they began, which is what one
//! killed there leaves, and [`integrity`](crate::integrity) closes it.
//!
//! [`End`] is how a run is ending, said once by whoever ends it, and
//! [`End::reason`] is what its `undeployed` carries.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::Arc;

use diverge_sdk::civilization::agent_log;
use diverge_sdk::civilization::lifecycle::{self as items, Provider, Reason};
use diverge_sdk::civilization::tool_log;
use diverge_sdk::shared::Identity;
use tokio::sync::oneshot;

use super::ToolKey;
use crate::logs::{Book, Entry, Live, Logs, Make, New, Place};
use crate::store::AgentId;

/// Where a run's log stands: what its lock holds.
#[derive(Debug, Default)]
pub enum Lifecycle {
    /// No run is deployed: before the first, and after every
    /// `undeployed`.
    #[default]
    Undeployed,
    /// The run of `epoch` is deployed on `provider`.
    Deployed {
        /// The run's number.
        epoch: u64,
        /// Where it is deployed: what its `undeployed` names.
        provider: Identity,
        /// Whether the log holds it working: after an `active`, before
        /// the `inactive` that answers it.
        active: bool,
        /// How many times it has ceased: how many `inactive`s the log
        /// holds of the run.
        ceased: u64,
        /// How many asks the run has been put: what the next is known by.
        asked: u64,
        /// The asks kept and not yet answered, by when they were asked;
        /// a tool's only.
        open: BTreeMap<u64, Open>,
        /// The open asks answered [`Answer::Interrupted`]: rule 3a.
        interrupted: BTreeSet<u64>,
    },
}

/// An ask kept and not yet answered.
#[derive(Debug)]
pub struct Open {
    /// Which kind it is.
    pub ask: Ask,
    /// Its `logs_index`, once it is written.
    pub place: Place,
}

/// Which kind an open ask is, for its interrupted answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// A tool call.
    Call,
    /// A resource read.
    Read,
}

/// The answer to an ask, as [`end`] takes it.
pub enum Answer<I> {
    /// The tool answered, or failed to in words of its own: kept, made
    /// of the `logs_index` of its ask.
    Kept(Box<dyn FnOnce(u64) -> I + Send>),
    /// The run's scope or its connection ended under the ask: nothing
    /// is kept now; the run's `undeployed` answers it — rule 3.
    Interrupted,
}

/// How a run is ending, said once, by whoever ends it first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Asked to end: gone idle, or its record deleted. Its `undeployed` carries no
    /// reason.
    Expected,
    /// Ended without anyone asking: its `undeployed` carries the
    /// reason.
    Unexpected(Reason),
}

impl End {
    /// What the run's `undeployed` carries.
    pub fn reason(self) -> Option<Reason> {
        match self {
            End::Expected => None,
            End::Unexpected(reason) => Some(reason),
        }
    }
}

/// One run's log as it is live — an agent's or a tool's: the lock every
/// write is made under, holding where the log stands and what the
/// database has not taken yet.
pub type RunLog<B> = Live<B, Lifecycle>;

/// A book a run's log is kept in: how each lifecycle item is written
/// in it. An agent's and a tool's write the same JSON.
pub trait RunBook: Book + Send + Sync + 'static {
    /// `deployed`.
    fn deployed(deployed: items::Deployed) -> <Self::Entry as Entry>::Item;
    /// `active`.
    fn active() -> <Self::Entry as Entry>::Item;
    /// `inactive`.
    fn inactive() -> <Self::Entry as Entry>::Item;
    /// `undeployed`.
    fn undeployed(undeployed: items::Undeployed) -> <Self::Entry as Entry>::Item;
    /// How the interrupted answer to an open ask is made of its
    /// `logs_index`, when the book keeps asks.
    fn interrupted(ask: Ask) -> Option<fn(u64) -> <Self::Entry as Entry>::Item>;
}

impl RunBook for AgentId {
    fn deployed(deployed: items::Deployed) -> agent_log::Item {
        agent_log::Item::Deployed(agent_log::Deployed { r#type: Default::default(), deployed })
    }

    fn active() -> agent_log::Item {
        agent_log::Item::Active(agent_log::Active { r#type: Default::default() })
    }

    fn inactive() -> agent_log::Item {
        agent_log::Item::Inactive(agent_log::Inactive { r#type: Default::default() })
    }

    fn undeployed(undeployed: items::Undeployed) -> agent_log::Item {
        agent_log::Item::Undeployed(agent_log::Undeployed { r#type: Default::default(), undeployed })
    }

    /// An agent's log keeps no asks.
    fn interrupted(_ask: Ask) -> Option<fn(u64) -> agent_log::Item> {
        None
    }
}

impl RunBook for ToolKey {
    fn deployed(deployed: items::Deployed) -> tool_log::Item {
        tool_log::Item::Deployed(deployed)
    }

    fn active() -> tool_log::Item {
        tool_log::Item::Active
    }

    fn inactive() -> tool_log::Item {
        tool_log::Item::Inactive
    }

    fn undeployed(undeployed: items::Undeployed) -> tool_log::Item {
        tool_log::Item::Undeployed(undeployed)
    }

    fn interrupted(ask: Ask) -> Option<fn(u64) -> tool_log::Item> {
        Some(match ask {
            Ask::Call => |call| tool_log::Item::CallInterrupted(tool_log::CallInterrupted { call }),
            Ask::Read => |read| tool_log::Item::ReadInterrupted(tool_log::ReadInterrupted { read }),
        })
    }
}

/// What a run's log is written with, one after another.
type Entries<B> = Vec<New<<<B as Book>::Entry as Entry>::Item>>;

/// Rule 6: `work` in a task of its own, waited for. A task that
/// panicked answers `None`.
async fn whole<T: Send + 'static>(work: impl Future<Output = T> + Send + 'static) -> Option<T> {
    tokio::spawn(work).await.ok()
}

/// `ask` answered as interrupted, where the book keeps asks.
fn interrupted<B: RunBook>(ask: Open, entries: &mut Entries<B>) {
    if let Some(make) = B::interrupted(ask.ask) {
        entries.push(New { make: Make::Answer(ask.place, Box::new(make)), told: None });
    }
}

/// Rule 4's closing: what it keeps, in order — every open ask answered
/// as interrupted, `inactive` when active, `undeployed` — the log left
/// undeployed. Whether the run was active.
fn close<B: RunBook>(state: &mut Lifecycle, reason: Option<Reason>, entries: &mut Entries<B>) -> bool {
    let Lifecycle::Deployed { provider, active, open, .. } = std::mem::take(state) else {
        return false;
    };
    for ask in open.into_values() {
        interrupted::<B>(ask, entries);
    }
    if active {
        entries.push(B::inactive().into());
    }
    let undeployed = items::Undeployed { provider: Provider { identity: provider }, reason, interrupted: active };
    entries.push(B::undeployed(undeployed).into());
    active
}

/// Rule 1: the run of `epoch` deployed on `provider`, by `cause`.
pub async fn deployed<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, epoch: u64, provider: Identity, cause: items::Cause) {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        if held.forgotten() {
            return;
        }
        let mut entries = Vec::new();
        close::<B>(&mut held.state, None, &mut entries);
        entries.push(B::deployed(items::Deployed { provider: Provider { identity: provider.clone() }, cause }).into());
        held.state = Lifecycle::Deployed { epoch, provider, active: false, ceased: 0, asked: 0, open: BTreeMap::new(), interrupted: BTreeSet::new() };
        log.keep_all(&logs, &mut held, entries).await;
    })
    .await;
}

/// Rule 2: the run of `epoch` working, or not, as `working` says once
/// the lock is held. Whether the log moved.
pub async fn active<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, epoch: u64, working: impl FnOnce() -> bool + Send + 'static) -> bool {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        let Lifecycle::Deployed { epoch: deployed, active, ceased, .. } = &mut held.state else {
            return false;
        };
        if *deployed != epoch {
            return false;
        }
        let working = working();
        if *active == working {
            return false;
        }
        *active = working;
        if !working {
            *ceased += 1;
        }
        let item = if working { B::active() } else { B::inactive() };
        log.keep(&logs, &mut held, [item.into()]).await;
        true
    })
    .await
    .unwrap_or(false)
}

/// Rule 3: the ask kept for the run of `epoch`, open: what it is known
/// by, and whether it made the run active; `None` when it was not kept.
pub async fn begin<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, epoch: u64, item: <B::Entry as Entry>::Item, ask: Ask) -> Option<(u64, bool)> {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        let Lifecycle::Deployed { epoch: deployed, active, asked, open, .. } = &mut held.state else {
            return None;
        };
        if *deployed != epoch {
            return None;
        }
        let began = open.is_empty() && !*active;
        *active = true;
        *asked += 1;
        let known = *asked;
        let place = match began {
            true => log.keep(&logs, &mut held, [B::active().into(), item.into()]).await.map(|[_, place]| place),
            false => log.keep(&logs, &mut held, [item.into()]).await.map(|[place]| place),
        }?;
        if let Lifecycle::Deployed { open, .. } = &mut held.state {
            open.insert(known, Open { ask, place });
        }
        Some((known, began))
    })
    .await
    .flatten()
}

/// Rules 3 and 3a: the ask known by `known` answered for the run of
/// `epoch` — or, interrupted, marked so and left open. An answer kept
/// proves the run alive: every ask marked interrupted is closed first.
/// Whether its answer left the run inactive.
pub async fn end<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, epoch: u64, known: u64, answer: Answer<<B::Entry as Entry>::Item>) -> bool {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        let Lifecycle::Deployed { epoch: deployed, active, ceased, open, interrupted: marked, .. } = &mut held.state else {
            return false;
        };
        if *deployed != epoch || !open.contains_key(&known) {
            return false;
        }
        let Answer::Kept(make) = answer else {
            marked.insert(known);
            return false;
        };
        let mut entries: Entries<B> = Vec::new();
        marked.remove(&known);
        let answered = open.remove(&known);
        // Rule 3a, in the order they were asked.
        for lost in std::mem::take(marked) {
            if let Some(ask) = open.remove(&lost) {
                interrupted::<B>(ask, &mut entries);
            }
        }
        if let Some(Open { place, .. }) = answered {
            entries.push(New { make: Make::Answer(place, make), told: None });
        }
        let ends = open.is_empty() && *active;
        if ends {
            *active = false;
            *ceased += 1;
            entries.push(B::inactive().into());
        }
        log.keep_all(&logs, &mut held, entries).await;
        ends
    })
    .await
    .unwrap_or(false)
}

/// Rule 4: the run of `epoch` down, for `reason`. Whether it was
/// active.
pub async fn undeployed<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, epoch: u64, reason: Option<Reason>) -> bool {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        if !matches!(&held.state, Lifecycle::Deployed { epoch: deployed, .. } if *deployed == epoch) {
            return false;
        }
        let mut entries = Vec::new();
        let active = close::<B>(&mut held.state, reason, &mut entries);
        log.keep_all(&logs, &mut held, entries).await;
        active
    })
    .await
    .unwrap_or(false)
}

/// Any other item — a chunk, a notification, an error, a command —
/// kept under the lock, moving nothing; not on a forgotten log. `told`
/// is told its index once it is written, and is dropped unsaid where it
/// never will be.
pub async fn note<B: RunBook>(logs: &Logs, log: &Arc<RunLog<B>>, item: <B::Entry as Entry>::Item, told: Option<oneshot::Sender<u64>>) {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        log.keep(&logs, &mut held, [New { make: Make::Item(item), told }]).await;
    })
    .await;
}

/// As [`note`], an item made of the stretch of work it is kept in, under
/// the lock it is kept under, so that no stretch ends between the two.
/// `make` is given which of the run of `epoch`'s stretches that is — the
/// same number for as long as the log keeps no `inactive` — or `None`
/// where that run is not deployed; what it answers beside the item is
/// answered here, and `None` where it was not called.
pub async fn note_within<B: RunBook, T: Send + 'static>(
    logs: &Logs,
    log: &Arc<RunLog<B>>,
    epoch: u64,
    make: impl FnOnce(Option<u64>) -> (<B::Entry as Entry>::Item, T) + Send + 'static,
    told: Option<oneshot::Sender<u64>>,
) -> Option<T> {
    let (logs, log) = (logs.clone(), Arc::clone(log));
    whole(async move {
        let mut held = log.hold().await;
        let stretch = match &held.state {
            Lifecycle::Deployed { epoch: deployed, ceased, .. } if *deployed == epoch => Some(*ceased),
            _ => None,
        };
        let (item, answer) = make(stretch);
        log.keep(&logs, &mut held, [New { make: Make::Item(item), told }]).await;
        answer
    })
    .await
}
