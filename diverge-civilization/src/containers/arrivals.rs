//! The order an agent takes what it is asked in: the order the civilization
//! received the requests.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diverge_sdk::civilization::reference;
use tokio::sync::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard, watch};

use crate::store::agents::Agent;
use crate::store::AgentId;

/// How a request named its agent, kept from the moment it is read
/// until its lookups say which agent that is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written {
    /// By name.
    Name(String),
    /// By template and index.
    TemplateIndex(String, u64),
}

impl Written {
    /// What `agent` wrote.
    pub fn of(agent: &reference::Agent) -> Written {
        match agent {
            reference::Agent::Name { name } => Written::Name(name.clone()),
            reference::Agent::TemplateIndex { template, index } => Written::TemplateIndex(template.clone(), *index),
        }
    }
}

/// The two ways an agent is named, as its row has them: what an
/// earlier request still being looked up is held against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spellings {
    name: Option<String>,
    template: String,
    index: u64,
}

impl Spellings {
    /// The agent's.
    pub fn of(agent: &Agent) -> Spellings {
        Spellings { name: agent.name.clone(), template: agent.template.clone(), index: agent.index }
    }

    /// Whether `written` names this agent.
    fn named_by(&self, written: &Written) -> bool {
        match written {
            Written::Name(name) => self.name.as_ref() == Some(name),
            Written::TemplateIndex(template, index) => &self.template == template && self.index == *index,
        }
    }
}

/// What requests are ordered for: one order each.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    /// An agent: the order it takes its requests in.
    Agent(AgentId),
}

/// One target's requests whose target is known and which are not yet
/// admitted, by stamp.
#[derive(Debug)]
struct Queue {
    stamps: BTreeSet<u64>,
    /// Told whenever a stamp enters or leaves: what a request that is
    /// not at the head waits on.
    moved: watch::Sender<u64>,
}

/// What the one lock protects.
#[derive(Debug, Default)]
struct State {
    /// The stamp the last request was given.
    last: u64,
    /// The requests read whose agent is not yet known, each with what
    /// it wrote.
    unresolved: BTreeMap<u64, Written>,
    /// The requests whose target is known, by target. A target with
    /// none has no entry.
    queues: HashMap<Target, Queue>,
}

/// Every request for an agent that has been read and not yet admitted,
/// and the order they are admitted in. All the state the order has;
/// one per civilization, in [`Live`](crate::civilization::Live). The rules:
///
/// 1. **Stamped as it is read.** A request is given the next number of
///    one civilization-wide counter by whatever read it off its connection,
///    before the next request is read there:
///    [`unresolved`](Self::unresolved), its agent not yet known. The
///    stamp is its place, for good.
/// 2. **Looked up freely.** Nothing here is waited on while a request's
///    lookups run, and no request's lookups wait on another's.
/// 3. **Resolved.** Once its agent is known a request moves to that
///    agent's queue: [`Arrival::resolved`].
/// 4. **Its turn** — [`Arrival::turn`] — comes when both hold: its is
///    the lowest stamp in its target's queue; and no lower stamp is
///    still unresolved that wrote one of the two ways this agent is
///    named. A request that wrote another agent's name can never be
///    this agent's, so it is never waited on: one agent's requests
///    wait on nothing of another's.
/// 5. **Admitted at the head, then gone.** What has its turn is
///    admitted while it is still in the queue, and leaves after —
///    [`Arrival::leave`] — so the next is admitted after it.
/// 6. **Leaving is always possible, and is done before anything is
///    said.** A request refused, failed or dropped leaves at once,
///    wherever it is, and whoever handles it leaves before it writes
///    its requester any answer: a requester that reads slowly holds
///    nobody's place. An [`Arrival`] dropped where it stands leaves on
///    a task of its own, since a drop cannot wait.
/// 7. **One lock, never held across a wait.** Every method takes it,
///    moves a stamp, tells who waits, and lets it go.
/// 8. **A name that changes hands.** An agent is renamed only under
///    [`renaming`](Self::renaming), and a request reads its agent's
///    row and moves to the queue under [`reading`](Self::reading), so a
///    request that read the old name is in the queue before a later
///    one can read the new. A request written with a name the agent
///    was given only after a later request had been looked up is the
///    one case with no order: nothing ties that name to the agent when
///    the later one is judged.
#[derive(Debug)]
pub struct Arrivals {
    state: Mutex<State>,
    /// Told whenever an unresolved request leaves or resolves: what
    /// the head of a queue waits on.
    settled: watch::Sender<u64>,
    /// Rule 8.
    names: RwLock<()>,
}

impl Default for Arrivals {
    fn default() -> Self {
        Arrivals { state: Mutex::new(State::default()), settled: watch::channel(0).0, names: RwLock::new(()) }
    }
}

/// Where an [`Arrival`] stands.
#[derive(Debug)]
enum Place {
    /// Its agent is not yet known.
    Unresolved,
    /// In its target's queue, with that queue's signal.
    Queued(Target, watch::Receiver<u64>),
    /// It left.
    Gone,
}

/// One request's place in the order: rule 1's stamp, carried by
/// whoever handles the request from the moment it is read to the
/// moment it is admitted or let go.
#[derive(Debug)]
pub struct Arrival {
    arrivals: Arc<Arrivals>,
    stamp: u64,
    place: Place,
    /// The head's signal: rule 4.
    settled: watch::Receiver<u64>,
    /// Where the drop's leave is run: rule 6.
    runtime: tokio::runtime::Handle,
}

impl Arrivals {
    /// Rule 1, for a request that named an agent of this civilization's:
    /// stamped, and kept with what it wrote.
    pub async fn unresolved(self: &Arc<Self>, written: Written) -> Arrival {
        let settled = self.settled.subscribe();
        let mut state = self.state.lock().await;
        state.last += 1;
        let stamp = state.last;
        state.unresolved.insert(stamp, written);
        Arrival { arrivals: Arc::clone(self), stamp, place: Place::Unresolved, settled, runtime: tokio::runtime::Handle::current() }
    }

    /// Rule 8, a request's side: held while its agent's row is read
    /// and until it has [`resolved`](Arrival::resolved), with a
    /// database connection already in hand and nothing else acquired
    /// under it.
    pub async fn reading(&self) -> RwLockReadGuard<'_, ()> {
        self.names.read().await
    }

    /// Rule 8, a rename's side: held from just before the agent's name
    /// is written until its transaction has committed.
    pub async fn renaming(&self) -> RwLockWriteGuard<'_, ()> {
        self.names.write().await
    }

    /// The stamp taken out of wherever `place` says it is, and whoever
    /// waits told: rules 5 and 6.
    async fn remove(&self, stamp: u64, place: &Place) {
        let mut state = self.state.lock().await;
        match place {
            Place::Unresolved => {
                state.unresolved.remove(&stamp);
                self.settled.send_modify(|told| *told += 1);
            }
            Place::Queued(target, _) => state.leave(target, stamp),
            Place::Gone => {}
        }
    }
}

impl State {
    /// `stamp` into `target`'s queue, made where it is not there: the
    /// queue's signal, heard from here on.
    fn enter(&mut self, target: &Target, stamp: u64) -> watch::Receiver<u64> {
        let queue = self.queues.entry(target.clone()).or_insert_with(|| Queue { stamps: BTreeSet::new(), moved: watch::channel(0).0 });
        queue.stamps.insert(stamp);
        let moved = queue.moved.subscribe();
        queue.moved.send_modify(|told| *told += 1);
        moved
    }

    /// `stamp` out of `target`'s queue, and the queue forgotten with
    /// its last.
    fn leave(&mut self, target: &Target, stamp: u64) {
        let Some(queue) = self.queues.get_mut(target) else {
            return;
        };
        queue.stamps.remove(&stamp);
        if queue.stamps.is_empty() {
            self.queues.remove(target);
        } else {
            queue.moved.send_modify(|told| *told += 1);
        }
    }
}

impl Arrival {
    /// Rule 3: the request's agent is known, and it moves to that
    /// agent's queue. Nothing for one that is not unresolved.
    pub async fn resolved(&mut self, target: Target) {
        if !matches!(self.place, Place::Unresolved) {
            return;
        }
        let mut state = self.arrivals.state.lock().await;
        state.unresolved.remove(&self.stamp);
        let moved = state.enter(&target, self.stamp);
        self.arrivals.settled.send_modify(|told| *told += 1);
        drop(state);
        self.place = Place::Queued(target, moved);
    }

    /// Rule 4: wait for the request's turn. `spellings` are the ways
    /// its agent is named. Returns at once for a request that is not
    /// in a queue. Dropped midway, the request is where it was.
    pub async fn turn(&mut self, spellings: &Spellings) {
        loop {
            let Place::Queued(target, moved) = &mut self.place else {
                return;
            };
            let head = {
                let state = self.arrivals.state.lock().await;
                let Some(queue) = state.queues.get(target) else {
                    return;
                };
                let head = queue.stamps.first() == Some(&self.stamp);
                let held = state.unresolved.range(..self.stamp).any(|(_, written)| spellings.named_by(written));
                if head && !held {
                    return;
                }
                head
            };
            // The head waits for an unresolved request to settle, and
            // for a lower stamp that resolves into its own queue; any
            // other waits for its queue alone.
            if head {
                tokio::select! {
                    told = self.settled.changed() => {
                        if told.is_err() {
                            return;
                        }
                    }
                    told = moved.changed() => {
                        if told.is_err() {
                            return;
                        }
                    }
                }
            } else if moved.changed().await.is_err() {
                return;
            }
        }
    }

    /// Rules 5 and 6: the request leaves, wherever it is. Nothing the
    /// second time.
    pub async fn leave(&mut self) {
        let place = std::mem::replace(&mut self.place, Place::Gone);
        self.arrivals.remove(self.stamp, &place).await;
    }
}

/// Rule 6: an arrival dropped where it stands leaves, on a task of its
/// own.
impl Drop for Arrival {
    fn drop(&mut self) {
        let place = std::mem::replace(&mut self.place, Place::Gone);
        if matches!(place, Place::Gone) {
            return;
        }
        let (arrivals, stamp) = (Arc::clone(&self.arrivals), self.stamp);
        self.runtime.spawn(async move { arrivals.remove(stamp, &place).await });
    }
}
