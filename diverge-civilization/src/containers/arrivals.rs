//! The order an agent takes what it is asked in: the order the civilization
//! received the requests.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diverge_sdk::civilization::reference;
use tokio::sync::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard, watch};

use crate::commands::Commander;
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
    /// Each with the party that made the request.
    stamps: BTreeMap<u64, Commander>,
    /// Told whenever a stamp enters or leaves.
    moved: watch::Sender<u64>,
}

/// A request whose agent is not yet known.
#[derive(Debug)]
struct Unresolved {
    /// How it wrote its agent.
    written: Written,
    /// The party that made it.
    party: Commander,
    /// Whether a tool is being asked, or was, whether it is authorized:
    /// rule 9 of [`Arrivals`].
    asked: bool,
}

/// What the one lock protects.
#[derive(Debug, Default)]
struct State {
    /// The stamp the last request was given.
    last: u64,
    /// The requests read whose agent is not yet known.
    unresolved: BTreeMap<u64, Unresolved>,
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
/// 4. **Its turn** — [`Arrival::turn`] — comes when both hold: nothing
///    holds it, a lower stamp that is still unresolved and wrote one of
///    the two ways this agent is named; and every lower stamp in its
///    target's queue is itself held. A request that wrote another
///    agent's name can never be this agent's, so it is never waited on:
///    one agent's requests wait on nothing of another's.
/// 5. **Admitted in its turn, then gone.** What has its turn is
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
/// 9. **An authorizer holds its own caller alone.** A tool takes as long
///    as it takes to say whether a request is authorized. From when it is
///    asked — [`Arrival::asked`] — the request holds only what the same
///    party sent after it, and every other party's requests go on.
#[derive(Debug)]
pub struct Arrivals {
    state: Mutex<State>,
    /// Told whenever an unresolved request leaves, resolves, or comes to
    /// hold less: rule 9.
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
    party: Commander,
    place: Place,
    /// What it may be held by has changed: rule 4.
    settled: watch::Receiver<u64>,
    /// Where the drop's leave is run: rule 6.
    runtime: tokio::runtime::Handle,
}

impl Arrivals {
    /// Rule 1, for a request of `party`'s that named an agent of this
    /// civilization's: stamped, and kept with what it wrote.
    pub async fn unresolved(self: &Arc<Self>, written: Written, party: Commander) -> Arrival {
        let settled = self.settled.subscribe();
        let mut state = self.state.lock().await;
        state.last += 1;
        let stamp = state.last;
        state.unresolved.insert(stamp, Unresolved { written, party, asked: false });
        Arrival { arrivals: Arc::clone(self), stamp, party, place: Place::Unresolved, settled, runtime: tokio::runtime::Handle::current() }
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
    /// Whether the request `stamp` of `party`'s, for the agent
    /// `spellings` names, is held by one before it: rules 4 and 9.
    fn held(&self, stamp: u64, party: Commander, spellings: &Spellings) -> bool {
        self.unresolved
            .range(..stamp)
            .any(|(_, before)| spellings.named_by(&before.written) && (!before.asked || before.party == party))
    }

    /// `stamp` of `party`'s into `target`'s queue, made where it is not
    /// there: the queue's signal, heard from here on.
    fn enter(&mut self, target: &Target, stamp: u64, party: Commander) -> watch::Receiver<u64> {
        let queue = self.queues.entry(target.clone()).or_insert_with(|| Queue { stamps: BTreeMap::new(), moved: watch::channel(0).0 });
        queue.stamps.insert(stamp, party);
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
    /// Rule 9: a tool is asked whether the request is authorized, from
    /// now. Nothing for one that is not unresolved.
    pub async fn asked(&mut self) {
        let mut state = self.arrivals.state.lock().await;
        if let Some(unresolved) = state.unresolved.get_mut(&self.stamp) {
            unresolved.asked = true;
            self.arrivals.settled.send_modify(|told| *told += 1);
        }
    }

    /// Rule 3: the request's agent is known, and it moves to that
    /// agent's queue. Nothing for one that is not unresolved.
    pub async fn resolved(&mut self, target: Target) {
        if !matches!(self.place, Place::Unresolved) {
            return;
        }
        let mut state = self.arrivals.state.lock().await;
        state.unresolved.remove(&self.stamp);
        let moved = state.enter(&target, self.stamp, self.party);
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
            {
                let state = self.arrivals.state.lock().await;
                let Some(queue) = state.queues.get(target) else {
                    return;
                };
                if !state.held(self.stamp, self.party, spellings) && queue.stamps.range(..self.stamp).all(|(stamp, party)| state.held(*stamp, *party, spellings)) {
                    return;
                }
            }
            // What is unresolved holds less, or its queue moved.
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
