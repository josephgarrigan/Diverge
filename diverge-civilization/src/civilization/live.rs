//! What is live: nobody's record, gone at restart.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};

use arc_swap::ArcSwap;
use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use diverge_sdk::civilization::endpoints::providers::Status;
use diverge_sdk::provider::endpoints::capacity::server::response::Frame as CapacityFrame;
use diverge_sdk::provider::endpoints::info::server::response::Frame as Info;
use tokio::sync::{Mutex, watch};

use chrono::{DateTime, Utc};


use super::{Capacity, Changes, Kind};
use crate::containers::eager::State;
use crate::containers::lifecycle::{RunBook, RunLog};
use crate::logs::Logs;
use crate::containers::message::Waiting;
use crate::containers::{AgentRun, Called, Guard, Holds, Key, Start, ToolKey, ToolRun};
use crate::judge::AgentState;
use crate::pool::{Down, Picked};
use crate::database::{Holder, Scope};
use diverge_sdk::civilization::endpoints::postgres::compartments::Compartment;
use crate::store::agents::Agent;
use crate::store::{self, AccountId, AgentId, Store};
use crate::civilizations::Remote;
use crate::providers::Provider;

/// The live state of the civilization: which accounts have a client
/// connected as them, and how many; which providers the civilization works
/// with, the connections it has to each, the capacity each last
/// answered and what the civilization holds open on it; which remote civilizations it
/// holds a connection to through them; which providers hold which image,
/// and the pull scope held on each; every agent's log as
/// it is appended and watched; which agents and tools run, and what is
/// live for each; and every agent's outbox, the messages admitted for
/// it and not yet sent. Behind async mutexes, held for a lookup and never
/// across anything that waits on the outside.
#[derive(Default)]
pub struct Live {
    /// Connections per account, for the accounts with any.
    connected: Mutex<HashMap<AccountId, usize>>,
    /// Every client connection's closer, by the account it is connected as,
    /// each by the key its connection was given: what
    /// [`disconnect`](Self::disconnect) tells.
    closers: Mutex<HashMap<AccountId, HashMap<u64, watch::Sender<bool>>>>,
    /// The key the next closer is given.
    next_closer: Mutex<u64>,
    /// The tools working now — a call or a read in flight — as their
    /// logs mark them `active`; a tool leaves when it ceases, when its
    /// run ends, and when it is deleted.
    busy_tools: Mutex<HashSet<ToolKey>>,
    /// Every provider the civilization works with now, by its identity: one
    /// for every enabled record, with its connections. See
    /// [`Provider`].
    providers: Mutex<HashMap<Identity, Arc<Provider>>>,
    /// Every agent's log that has been appended to or watched since
    /// the start, by agent, while the agent is on record: see [`kept`].
    logs: Mutex<HashMap<AgentId, Arc<RunLog<AgentId>>>>,
    /// Every tool's log that has been appended to or watched since the
    /// start, by tool, while the tool is on record.
    tool_logs: Mutex<HashMap<ToolKey, Arc<RunLog<ToolKey>>>>,
    /// The number the next run is given: what its log's lifecycle is
    /// kept under.
    next_epoch: Mutex<u64>,
    /// One lock per agent and tool a start is made or waited on for
    /// now, taken for the length of a start: two starts of one are
    /// served one after the other, so a run is deployed once. An entry
    /// leaves once nobody holds its lock: see [`started`](Self::started).
    starting: Mutex<HashMap<Key, Arc<Start>>>,
    /// The name of every agent a run says now, its own or a tool's it
    /// owns, by agent: see [`Called`].
    called: Mutex<HashMap<AgentId, Weak<Called>>>,
    /// Every agent's outbox: the messages admitted for it and not yet
    /// taken by its pump, in the order they were admitted. An entry
    /// there is a pump running, and no entry is none: see
    /// [`admit`](Self::admit).
    outboxes: Mutex<HashMap<AgentId, Vec<Waiting>>>,
    /// Every account's command log being
    /// appended to or watched now; a tool's commands are in its tool
    /// log. See [`command_log`](Self::command_log).
    command_logs: Mutex<HashMap<AccountId, Arc<Log>>>,
    /// The agents running now.
    agents: Mutex<HashMap<AgentId, Arc<AgentRun>>>,
    /// The tools running now, or joined: records and tools.
    tools: Mutex<HashMap<ToolKey, Arc<ToolRun>>>,
    /// Every eager tool kept now, run or no run, by its tool —
    /// one whose image's mode is eager — while any agent has it or
    /// anything names it its authorizer: its supervisor, and what its last start came to.
    eager: Mutex<HashMap<ToolKey, Arc<State>>>,
    /// Every eager agent kept now, run or no run, by its id — an agent
    /// whose template's image's mode is eager — for as long as it is on
    /// record: its supervisor, and what its last start came to.
    eager_agents: Mutex<HashMap<AgentId, Arc<State>>>,
    /// What holds each tool up from outside its run — the active
    /// agents it is served to, an eager tool's attachments — by its
    /// key, run or no run: see [`Holds`].
    /// An entry leaves once it holds nothing: see
    /// [`release_holds`](Self::release_holds).
    holds: Mutex<HashMap<ToolKey, Arc<Holds>>>,
    /// Every compartment's role touched since the start, by the role:
    /// its password, in memory only. By the role and not by the
    /// container, since a role two containers reach has one password.
    scopes: Mutex<HashMap<String, Arc<Scope>>>,
    /// The backend key of every session open now, a container's or a
    /// client's, and whose it is: what a cancel is judged by.
    backends: Mutex<HashMap<(i32, i32), Holder>>,
    /// Every connection open through the database now, a container's
    /// or a client's, by a number of the civilization's: whose it is, the
    /// compartment it reaches, and when it was opened.
    connections: Mutex<HashMap<u64, (Holder, Compartment, DateTime<Utc>)>>,
    /// The next connection number.
    next_connection: Mutex<u64>,
    /// The word that a kind changed, for the lists kept open.
    changes: Changes,
    /// The civilization's Store on each connected provider that keeps one,
    /// as its listing streams it.
    images: Mutex<HashMap<Identity, Arc<crate::images::Mirror>>>,
    /// What each open `requests create` scope holds that its row
    /// cannot: see [`Asking`](crate::requests::Asking).
    pub requests: crate::requests::Asking,
    /// Every request for an agent that has been read and is not yet
    /// admitted, and the order they are admitted in: see
    /// [`Arrivals`](crate::containers::Arrivals).
    pub arrivals: Arc<crate::containers::Arrivals>,
    /// Every message to be relayed that has been read and is not yet
    /// answered, and the order each sender's are handed on in: see
    /// [`Relays`](crate::serve::relay::Relays).
    pub relays: Arc<crate::serve::relay::Relays>,
    /// Held by whoever applies a change of a provider's or a remote
    /// civilization's record to what is live, from its reading the record to
    /// its having applied it: one at a time, so the last to apply
    /// applied the records as they are.
    pub reconciling: Mutex<()>,
    /// Held by whoever reads what holds an eager tool, from its reading
    /// the records to the tool being kept or kept no more by them: one at
    /// a time, so the last to act acted on the records as they are.
    pub keeping: Mutex<()>,
    /// Every remote civilization the civilization keeps connections to, by its
    /// record's ID: one for every record with an address. See
    /// [`Remote`].
    remotes: Mutex<HashMap<CivilizationId, Arc<Remote>>>,
    /// Each connected provider's capacity cell, by identity: a
    /// snapshot map, swapped whole when a provider connects or
    /// disconnects, so a reader looks a cell up under no lock at any
    /// time. The cell itself is read the same way: see [`Capacity`].
    capacities: ArcSwap<HashMap<Identity, Arc<Capacity>>>,
}

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Live")
    }
}

/// One command log as it is live — an account's: it stands nowhere, and
/// its lock holds what the database has not taken yet alone.
pub type Log = crate::logs::Live<AccountId, ()>;

impl Live {
    /// Nothing live.
    pub fn new() -> Self {
        Live::default()
    }

    /// A closer for one client connection as the account: its key, and
    /// the word that it is to close, which [`disconnect`](Self::disconnect)
    /// turns `true`. The connection forgets it with
    /// [`close`](Self::close) when it ends.
    pub async fn open(&self, account: AccountId) -> (u64, watch::Receiver<bool>) {
        let key = {
            let mut next = self.next_closer.lock().await;
            *next += 1;
            *next
        };
        let (closer, closing) = watch::channel(false);
        self.closers.lock().await.entry(account).or_default().insert(key, closer);
        (key, closing)
    }

    /// The connection of `key`, as the account, ended: its closer
    /// forgotten.
    pub async fn close(&self, account: AccountId, key: u64) {
        let mut closers = self.closers.lock().await;
        if let Some(keyed) = closers.get_mut(&account) {
            keyed.remove(&key);
            if keyed.is_empty() {
                closers.remove(&account);
            }
        }
    }

    /// How many client connections are open as the account.
    pub async fn clients(&self, account: AccountId) -> usize {
        self.closers.lock().await.get(&account).map_or(0, HashMap::len)
    }

    /// Tell every client connection as the account to close. It does not wait for them to end — each ends its own
    /// session, its scopes and its count — so a connection may close
    /// itself; one told sends nothing more.
    pub async fn disconnect(&self, account: AccountId) {
        for closer in self.closers.lock().await.get(&account).into_iter().flat_map(HashMap::values) {
            closer.send_replace(true);
        }
    }

    /// Count a connection as the account in. The connection counts
    /// itself out with [`leave`](Self::leave) when it ends. Whether it
    /// is the first, which the caller keeps as the account's
    /// `last_connected`.
    pub async fn enter(&self, id: AccountId) -> bool {
        let first = {
            let mut connected = self.connected.lock().await;
            let count = connected.entry(id).or_insert(0);
            *count += 1;
            *count == 1
        };
        if first {
            self.changes.changed(Kind::Accounts);
        }
        first
    }

    /// Count a connection as the account out. Whether it was the last.
    pub async fn leave(&self, id: AccountId) -> bool {
        let last = {
            let mut connected = self.connected.lock().await;
            match connected.get_mut(&id) {
                Some(count) => {
                    *count -= 1;
                    if *count == 0 {
                        connected.remove(&id);
                        true
                    } else {
                        false
                    }
                }
                None => false,
            }
        };
        if last {
            self.changes.changed(Kind::Accounts);
        }
        last
    }

    /// Whether a client is connected as the account now.
    pub async fn is_connected(&self, id: AccountId) -> bool {
        self.connected.lock().await.contains_key(&id)
    }

    /// Every account a client is connected as now: one snapshot, for
    /// a list that asks about each.
    pub async fn connected(&self) -> HashSet<AccountId> {
        self.connected.lock().await.keys().copied().collect()
    }

    /// The provider `identity`, if the civilization works with it now: its
    /// record is enabled.
    pub async fn provider_entry(&self, identity: &Identity) -> Option<Arc<Provider>> {
        self.providers.lock().await.get(identity).cloned()
    }

    /// The provider `identity`: the one the civilization has, or the one
    /// `begin` makes, kept from now. Looked for and kept in one step,
    /// so two that ask at once have the one provider.
    pub async fn keep_provider(&self, identity: &Identity, begin: impl FnOnce() -> Arc<Provider>) -> Arc<Provider> {
        Arc::clone(self.providers.lock().await.entry(identity.clone()).or_insert_with(begin))
    }

    /// The provider `identity` taken out of what is live, for whoever
    /// ends it: nothing picks a connection of it from now.
    pub async fn drop_provider(&self, identity: &Identity) -> Option<Arc<Provider>> {
        self.providers.lock().await.remove(identity)
    }

    /// Every provider taken out of what is live: the civilization is
    /// stopping.
    pub async fn drain_providers(&self) -> Vec<(Identity, Arc<Provider>)> {
        self.providers.lock().await.drain().collect()
    }

    /// The provider `identity` has come to have a connection the
    /// civilization uses: a capacity cell made for it, for its poller to
    /// fill, and the word said that the provider is connected.
    pub fn provider_up(&self, identity: &Identity) -> Arc<Capacity> {
        let cell = Arc::new(Capacity::new());
        self.capacities.rcu(|map| {
            let mut map = HashMap::clone(map);
            map.insert(identity.clone(), Arc::clone(&cell));
            map
        });
        self.changes.changed(Kind::Providers);
        cell
    }

    /// The provider `identity` has no connection the civilization uses any
    /// more: its capacity cell and the mirror of its Store let go, the mirror
    /// failed, and the words said.
    pub async fn provider_down(&self, identity: &Identity) {
        self.capacities.rcu(|map| {
            let mut map = HashMap::clone(map);
            map.remove(identity);
            map
        });
        self.changes.changed(Kind::Providers);
        // A mirror let go is failed, where its listing had not said so
        // itself: whoever waits for it to be whole is answered, and
        // nobody waits on a listing nothing feeds.
        let gone = || "the provider is not connected now".to_string();
        if let Some(mirror) = self.images.lock().await.remove(identity) {
            if !matches!(mirror.whole(), crate::images::Whole::Failed(_)) {
                mirror.failed(gone());
            }
            self.changes.changed(Kind::Images);
        }
    }

    /// A fresh mirror for the civilization's Store on the provider, kept for
    /// its connection's life: what its listing's watch fills.
    pub async fn mirror_store(&self, identity: Identity) -> Arc<crate::images::Mirror> {
        let mirror = Arc::new(crate::images::Mirror::new());
        self.images.lock().await.insert(identity, Arc::clone(&mirror));
        mirror
    }

    /// The mirror of the civilization's Store on the provider, if it is
    /// connected and keeps one.
    pub async fn store(&self, identity: &Identity) -> Option<Arc<crate::images::Mirror>> {
        self.images.lock().await.get(identity).cloned()
    }

    /// The kind changed: every list of it kept open reads again.
    pub fn changed(&self, kind: Kind) {
        self.changes.changed(kind);
    }

    /// Every word from now on, for a list kept open: subscribed
    /// before the records are read.
    pub fn changes(&self) -> tokio::sync::broadcast::Receiver<Kind> {
        self.changes.subscribe()
    }

    /// Whether the civilization uses the provider now: it has a connection
    /// to it, of the civilization's own version. A provider still being
    /// asked, and one of another version, are not connected.
    pub async fn is_provider_connected(&self, identity: &Identity) -> bool {
        self.provider_entry(identity).await.is_some_and(|provider| provider.pool.size() > 0)
    }

    /// Where the civilization stands with the provider, as a list reports
    /// it: connected while it has a connection the civilization uses, with
    /// what the provider answered; a different version while one of
    /// another version is held; else disconnected, with why the last
    /// connection was not made or was lost.
    pub async fn provider_status(&self, identity: &Identity) -> Status {
        let Some(provider) = self.provider_entry(identity).await else {
            return Status::Disconnected { reason: None };
        };
        if let Some(link) = provider.pool.first().await {
            return Status::Connected { info: (*link.info).clone() };
        }
        if let Some(info) = provider.shared.different().await {
            return Status::DifferentVersion { info: (*info).clone() };
        }
        Status::Disconnected { reason: provider.pool.failure() }
    }

    /// Every provider the civilization uses now: one snapshot, for whoever
    /// asks them all.
    pub async fn connected_providers(&self) -> HashSet<Identity> {
        self.providers.lock().await.iter().filter(|(_, provider)| provider.pool.size() > 0).map(|(identity, _)| identity.clone()).collect()
    }

    /// A connection to the provider, picked for one request — see
    /// [`Picked`] for how long it is held — or why there is none: the
    /// civilization does not work with the provider now, or its pool has no
    /// connection to give. See [`pool`](crate::pool) for which is
    /// picked, and for when one is opened for the request.
    pub async fn provider(&self, identity: &Identity) -> Result<Picked, Down> {
        match self.provider_entry(identity).await {
            Some(provider) => provider.pool.pick().await,
            None => Err(Down("the provider is not enabled".to_string())),
        }
    }

    /// The provider's info — its capabilities — if the civilization uses it
    /// now: what every ask of it is held within. Every connection of a
    /// provider answered the same, so it is read off any.
    pub async fn capabilities(&self, identity: &Identity) -> Option<Arc<Info>> {
        let provider = self.provider_entry(identity).await?;
        provider.pool.first().await.map(|link| Arc::clone(&link.info))
    }

    /// The provider's capacity cell, if the civilization uses it now: under
    /// no lock, at any time.
    pub fn capacity_cell(&self, identity: &Identity) -> Option<Arc<Capacity>> {
        self.capacities.load().get(identity).cloned()
    }

    /// The provider's latest capacity answer, if the civilization uses it
    /// now and it has answered once: under no lock, at any time.
    pub fn capacity(&self, identity: &Identity) -> Option<Arc<CapacityFrame>> {
        self.capacity_cell(identity).and_then(|cell| cell.latest())
    }

    /// Something changed the provider's capacity: its poller asks
    /// again, now. Nothing waits for the answer; a provider not
    /// connected is nothing to nudge.
    pub fn nudge_capacity(&self, identity: &Identity) {
        if let Some(cell) = self.capacity_cell(identity) {
            cell.nudge();
        }
    }


    /// The agent's log, live: the one every append and every watch of
    /// that log goes through, kept as [`kept`] states. A deleted
    /// agent's is a log that keeps nothing, made fresh and never kept.
    pub async fn log(&self, logs: &Logs, store: &Store, id: AgentId) -> Arc<RunLog<AgentId>> {
        kept(&self.logs, logs, store, id, Key::Agent(id)).await
    }

    /// The agent is deleted: its log forgotten — what waits in it
    /// dropped, and nothing kept on it again, by any writer that still
    /// holds it — and let go, which
    /// ends every watch on it once the last append has let go; its
    /// start lock let go once nobody holds it.
    pub async fn end_log(&self, logs: &Logs, id: AgentId) {
        let log = self.logs.lock().await.remove(&id);
        if let Some(log) = log {
            log.forget(logs).await;
        }
        self.started(Key::Agent(id)).await;
    }

    /// The tool's log, live: the one every append and every watch of
    /// that log goes through, kept as [`kept`] states. A deleted tool's
    /// is a log that keeps nothing, made fresh and never kept.
    pub async fn tool_log(&self, logs: &Logs, store: &Store, key: ToolKey) -> Arc<RunLog<ToolKey>> {
        kept(&self.tool_logs, logs, store, key, Key::Tool(key)).await
    }

    /// The tool is deleted: its log forgotten and let go, as
    /// [`end_log`](Self::end_log) does an agent's, and the tool marked
    /// working no more.
    pub async fn end_tool_log(&self, logs: &Logs, key: ToolKey) {
        let log = self.tool_logs.lock().await.remove(&key);
        if let Some(log) = log {
            log.forget(logs).await;
        }
        self.busy_tools.lock().await.remove(&key);
        self.started(Key::Tool(key)).await;
    }

    /// A fresh number for a run.
    pub async fn epoch(&self) -> u64 {
        let mut next = self.next_epoch.lock().await;
        *next += 1;
        *next
    }

    /// The lock a start of `key` is made under: see `starting`. The
    /// caller lets it go, then calls [`started`](Self::started).
    pub async fn starting(&self, key: Key) -> Arc<Start> {
        Arc::clone(self.starting.lock().await.entry(key).or_default())
    }

    /// `key`'s row is gone, its delete committed: a start of it made
    /// now is given up, however long its container would take to come
    /// up. See [`Starting::unless_deleted`](crate::containers::Starting::unless_deleted).
    pub async fn deleted(&self, key: Key) {
        if let Some(start) = self.starting.lock().await.get(&key) {
            start.deleted.send_replace(true);
        }
    }

    /// A start of `key` let its lock go: the entry forgotten when nobody
    /// holds it any more. Every clone is made under the map's lock, so
    /// one found unshared here stays unshared.
    pub async fn started(&self, key: Key) {
        let mut starting = self.starting.lock().await;
        if starting.get(&key).is_some_and(|lock| Arc::strong_count(lock) == 1) {
            starting.remove(&key);
        }
    }

    /// The cell of the agent's name, which its row, just read under the
    /// name guard, has as `name`: the one there, or a new one, kept for
    /// as long as anything holds it. See [`Called`].
    pub async fn called(&self, id: AgentId, name: &Option<String>) -> Arc<Called> {
        let mut cells = self.called.lock().await;
        if let Some(called) = cells.get(&id).and_then(Weak::upgrade) {
            return called;
        }
        cells.retain(|_, called| called.strong_count() > 0);
        let called = Arc::new(Called::new(name.clone()));
        cells.insert(id, Arc::downgrade(&called));
        called
    }

    /// The agent is named `name`, committed, the name guard still held
    /// for the change: whatever runs says so from here on. Nothing
    /// where nothing running says its name.
    pub async fn renamed(&self, id: AgentId, name: Option<String>) {
        if let Some(called) = self.called.lock().await.get(&id).and_then(Weak::upgrade) {
            called.set(name);
        }
    }

    /// A message admitted to the agent's outbox, behind every message
    /// admitted before it. The rules, which every one of the outbox's
    /// four methods keeps under the one map lock, so that an entry
    /// there is exactly a pump running:
    ///
    /// 1. **The first makes the entry.** A message admitted where there
    ///    is no entry makes one, and `true` is the word that it did:
    ///    the caller starts the agent's pump, at once and before it
    ///    waits on anything —
    ///    [`message::admit`](crate::containers::message::admit). Every
    ///    other is pushed behind what waits, and `false`.
    /// 2. **Only the pump takes.** [`take_waiting`](Self::take_waiting)
    ///    hands the pump everything waiting, in order, and leaves the
    ///    entry, empty: the pump is still running.
    /// 3. **Only the pump ends it.** [`waiting`](Self::waiting) is the
    ///    pump's look before each batch: an entry with nothing waiting
    ///    is removed in that look, and the pump ends on its word — so a
    ///    message admitted before the look is seen by it, and one
    ///    admitted after finds no entry and starts the next pump.
    /// 4. **A pump that died is forgotten whole.**
    ///    [`forget_outbox`](Self::forget_outbox) removes the entry with
    ///    whatever waits in it, each dropped unanswered, which its
    ///    handler reports as an error; the next message admitted
    ///    starts a pump afresh.
    pub async fn admit(&self, id: AgentId, waiting: Waiting) -> bool {
        let mut outboxes = self.outboxes.lock().await;
        match outboxes.get_mut(&id) {
            Some(outbox) => {
                outbox.push(waiting);
                false
            }
            None => {
                outboxes.insert(id, vec![waiting]);
                true
            }
        }
    }

    /// Rule 3 of [`admit`](Self::admit), the pump's look: the agent's
    /// record as the latest message waiting carries it, while anything
    /// waits; else the entry removed, and `None`, on which the pump
    /// ends.
    pub async fn waiting(&self, id: AgentId) -> Option<Agent> {
        let mut outboxes = self.outboxes.lock().await;
        match outboxes.get(&id).and_then(|outbox| outbox.last()) {
            Some(waiting) => Some(waiting.agent.clone()),
            None => {
                outboxes.remove(&id);
                None
            }
        }
    }

    /// Rule 2 of [`admit`](Self::admit): everything waiting for the
    /// agent, in the order it was admitted, taken by its pump; the
    /// entry stays.
    pub async fn take_waiting(&self, id: AgentId) -> Vec<Waiting> {
        self.outboxes.lock().await.get_mut(&id).map(std::mem::take).unwrap_or_default()
    }

    /// Rule 4 of [`admit`](Self::admit): the agent's pump died, and its
    /// entry is forgotten with whatever waits in it.
    pub async fn forget_outbox(&self, id: AgentId) {
        self.outboxes.lock().await.remove(&id);
    }

    /// A requester's command log, live: the one every append and every
    /// watch of that log goes through. The rules, so the map holds only
    /// what is in use:
    ///
    /// 1. **Made for its first user.** An entry is made by the first
    ///    append or watch that asks while there is none; every caller
    ///    is an account the store has.
    /// 2. **Gone with its last.** Every user calls
    ///    [`release_command_log`](Self::release_command_log) once it
    ///    has let go of the log and of its watch, and the entry leaves
    ///    when nothing holds or watches it. A log with an entry waiting
    ///    is held, by [`Logs`], and stays. Its latest index is then
    ///    the latest since the entry was made, which is all a watch
    ///    reads: what is appended after it subscribed.
    /// 3. **Gone with its account,** at once: the sender's end ends
    ///    every watch on it once the last append has let go, and what
    ///    waits in it is dropped.
    pub async fn command_log(&self, account: AccountId) -> Arc<Log> {
        let mut logs = self.command_logs.lock().await;
        Arc::clone(logs.entry(account).or_insert_with(|| Arc::new(Log::new(account))))
    }

    /// Rule 2 of [`command_log`](Self::command_log): the requester's
    /// command log forgotten when nothing holds or watches it now.
    pub async fn release_command_log(&self, account: AccountId) {
        let mut logs = self.command_logs.lock().await;
        if logs.get(&account).is_some_and(|log| Arc::strong_count(log) == 1 && log.latest.receiver_count() == 0) {
            logs.remove(&account);
        }
    }

    /// Rule 3 of [`command_log`](Self::command_log): the account is
    /// deleted, and its command log forgotten, with what waits in it.
    pub async fn end_command_log(&self, logs: &Logs, account: AccountId) {
        let log = self.command_logs.lock().await.remove(&account);
        if let Some(log) = log {
            log.forget(logs).await;
        }
    }

    /// The agent's run, if it is up.
    pub async fn agent_run(&self, id: AgentId) -> Option<Arc<AgentRun>> {
        self.agents.lock().await.get(&id).cloned()
    }

    /// The agent is running.
    pub async fn insert_agent(&self, run: Arc<AgentRun>) {
        self.agents.lock().await.insert(run.id, run);
    }

    /// The agent's run `run` is over: forgotten as live, once, and only
    /// while it is the run live under its id — a late end of an older
    /// run never evicts a newer one. Whether it was.
    pub async fn remove_agent_if(&self, run: &Arc<AgentRun>) -> bool {
        let mut agents = self.agents.lock().await;
        match agents.get(&run.id) {
            Some(live) if Arc::ptr_eq(live, run) => agents.remove(&run.id).is_some(),
            _ => false,
        }
    }

    /// Whether `run` is the agent's run live now.
    pub async fn is_agent_run(&self, run: &Arc<AgentRun>) -> bool {
        self.agents.lock().await.get(&run.id).is_some_and(|live| Arc::ptr_eq(live, run))
    }

    /// Every agent running now.
    pub async fn agent_runs(&self) -> Vec<Arc<AgentRun>> {
        self.agents.lock().await.values().cloned().collect()
    }

    /// The agents active now — a loop running, or an exchange in
    /// flight: one snapshot for a list.
    pub async fn active_agents(&self) -> HashSet<AgentId> {
        self.agents
            .lock()
            .await
            .values()
            .filter(|run| run.is_active())
            .map(|run| run.id)
            .collect()
    }

    /// Every deployed agent's state now: one snapshot, for a list. An
    /// agent not among them is not deployed.
    pub async fn agent_states(&self) -> HashMap<AgentId, AgentState> {
        self.agents
            .lock()
            .await
            .values()
            .map(|run| (run.id, crate::serve::agents::state_of(Some(run))))
            .collect()
    }

    /// Mark the tool working, or not: a call or a read in flight.
    pub async fn set_busy(&self, key: ToolKey, busy: bool) {
        let mut tools = self.busy_tools.lock().await;
        if busy {
            tools.insert(key);
        } else {
            tools.remove(&key);
        }
    }

    /// Whether the tool is working now.
    pub async fn is_busy(&self, key: ToolKey) -> bool {
        self.busy_tools.lock().await.contains(&key)
    }

    /// Every tool working now: one snapshot, for a list.
    pub async fn busy_tools(&self) -> HashSet<ToolKey> {
        self.busy_tools.lock().await.clone()
    }

    /// The tool's run, if it is up.
    pub async fn tool_run(&self, key: ToolKey) -> Option<Arc<ToolRun>> {
        self.tools.lock().await.get(&key).cloned()
    }

    /// The tool is running, or joined.
    pub async fn insert_tool(&self, run: Arc<ToolRun>) {
        self.tools.lock().await.insert(run.id, run);
    }

    /// The tool's run `run` is over: forgotten as live, once, and only
    /// while it is the run live under its key, as
    /// [`remove_agent_if`](Self::remove_agent_if). Whether it was.
    pub async fn remove_tool_if(&self, run: &Arc<ToolRun>) -> bool {
        let mut tools = self.tools.lock().await;
        match tools.get(&run.id) {
            Some(live) if Arc::ptr_eq(live, run) => tools.remove(&run.id).is_some(),
            _ => false,
        }
    }

    /// Whether `run` is the tool's run live now.
    pub async fn is_tool_run(&self, run: &Arc<ToolRun>) -> bool {
        self.tools.lock().await.get(&run.id).is_some_and(|live| Arc::ptr_eq(live, run))
    }

    /// Every tool running now, records and tools.
    pub async fn tool_runs(&self) -> Vec<Arc<ToolRun>> {
        self.tools.lock().await.values().cloned().collect()
    }

    /// The tools active now, each with its container's id: one
    /// snapshot for a list.
    pub async fn active_tools(&self) -> HashMap<ToolKey, String> {
        self.tools
            .lock()
            .await
            .values()
            .map(|run| (run.id, run.container.clone()))
            .collect()
    }

    /// The eager tool's state, if it is kept.
    pub async fn eager_state(&self, key: ToolKey) -> Option<Arc<State>> {
        self.eager.lock().await.get(&key).cloned()
    }

    /// Keep `state` for the eager tool, unless one is kept already: the
    /// one kept, and whether it is the one handed in.
    pub async fn keep_eager_state(&self, key: ToolKey, state: Arc<State>) -> (Arc<State>, bool) {
        let mut eager = self.eager.lock().await;
        if let Some(kept) = eager.get(&key) {
            return (Arc::clone(kept), false);
        }
        eager.insert(key, Arc::clone(&state));
        (state, true)
    }

    /// The eager tool is kept no more: its state, once.
    pub async fn remove_eager_state(&self, key: ToolKey) -> Option<Arc<State>> {
        self.eager.lock().await.remove(&key)
    }

    /// What holds the tool from outside its run: the one entry kept
    /// under its key, made now if there was none. See [`Holds`].
    pub async fn holds(&self, key: ToolKey) -> Arc<Holds> {
        Arc::clone(self.holds.lock().await.entry(key).or_default())
    }

    /// One agent the tool is served to — in setup, with a
    /// message on its way, or active — holds it
    /// from now on, until the guard is dropped: counted in under the lock the entry
    /// is forgotten under, so the count is never an entry's that has
    /// left.
    pub async fn hold_agent(&self, key: ToolKey) -> Guard {
        self.holds.lock().await.entry(key).or_default().agents.enter()
    }

    /// Forget the tool's holds if they hold nothing: no agent counted,
    /// nothing attached, no run live under the key, no
    /// start of one in progress and no eager tool kept under it — so
    /// that nobody who could still count into the entry, or read it,
    /// has it. Asked whenever a hold is let go and whenever a run
    /// ends; an entry that holds something is left as it is.
    pub async fn release_holds(&self, key: ToolKey) {
        let mut holds = self.holds.lock().await;
        let Some(entry) = holds.get(&key) else {
            return;
        };
        if entry.any() {
            return;
        }
        if self.tools.lock().await.contains_key(&key) || self.eager.lock().await.contains_key(&key) || self.starting.lock().await.contains_key(&Key::Tool(key)) {
            return;
        }
        holds.remove(&key);
    }

    /// Every eager tool's state.
    pub async fn eager_states(&self) -> Vec<Arc<State>> {
        self.eager.lock().await.values().cloned().collect()
    }

    /// Keep `state` for the eager agent, unless one is kept already:
    /// the one kept, and whether it is this one.
    pub async fn keep_eager_agent(&self, id: AgentId, state: Arc<State>) -> (Arc<State>, bool) {
        let mut kept = self.eager_agents.lock().await;
        if let Some(state) = kept.get(&id) {
            return (Arc::clone(state), false);
        }
        kept.insert(id, Arc::clone(&state));
        (state, true)
    }

    /// The eager agent is kept no more: its state, once.
    pub async fn remove_eager_agent(&self, id: AgentId) -> Option<Arc<State>> {
        self.eager_agents.lock().await.remove(&id)
    }

    /// Whether the agent is kept: an eager agent on record.
    pub async fn is_kept_agent(&self, id: AgentId) -> bool {
        self.eager_agents.lock().await.contains_key(&id)
    }

    /// Every eager agent's state.
    pub async fn eager_agent_states(&self) -> Vec<Arc<State>> {
        self.eager_agents.lock().await.values().cloned().collect()
    }

    /// The role's password, live: the one there is, or one minted
    /// now.
    pub async fn scope(&self, role: String) -> Arc<Scope> {
        let mut scopes = self.scopes.lock().await;
        Arc::clone(scopes.entry(role.clone()).or_insert_with(|| Arc::new(Scope::new(role))))
    }

    /// The compartment is removed: its role's password is forgotten,
    /// and every one of its roles', which begin with its role and `_`.
    pub async fn forget_scopes_of(&self, role: &str) {
        let members = format!("{role}_");
        self.scopes
            .lock()
            .await
            .retain(|name, _| name != role && !name.starts_with(&members));
    }

    /// A session of the holder's was given the backend key.
    pub async fn register_backend(&self, backend: (i32, i32), holder: Holder) {
        self.backends.lock().await.insert(backend, holder);
    }

    /// The session is over.
    pub async fn forget_backend(&self, backend: (i32, i32)) {
        self.backends.lock().await.remove(&backend);
    }

    /// Whose session the backend key is, if any's.
    pub async fn backend_owner(&self, backend: (i32, i32)) -> Option<Holder> {
        self.backends.lock().await.get(&backend).cloned()
    }

    /// A connection is open through the database, a container's or a
    /// client's, reaching the compartment: its number, to close it by.
    pub async fn open_connection(&self, key: Holder, compartment: Compartment) -> u64 {
        let id = {
            let mut next = self.next_connection.lock().await;
            *next += 1;
            *next
        };
        self.connections.lock().await.insert(id, (key, compartment, Utc::now()));
        self.changes.changed(Kind::Postgres);
        id
    }

    /// The connection is closed.
    pub async fn close_connection(&self, id: u64) {
        if self.connections.lock().await.remove(&id).is_some() {
            self.changes.changed(Kind::Postgres);
        }
    }

    /// Every connection open now, oldest opened first, each by the
    /// civilization's own number for it.
    pub async fn connections(&self) -> Vec<(u64, Holder, Compartment, DateTime<Utc>)> {
        let mut all: Vec<(u64, Holder, Compartment, DateTime<Utc>)> = self
            .connections
            .lock()
            .await
            .iter()
            .map(|(id, (holder, compartment, opened))| (*id, holder.clone(), compartment.clone(), *opened))
            .collect();
        all.sort_by_key(|(id, _, _, opened)| (*opened, *id));
        all
    }

    /// How many connections are held through the compartment now,
    /// containers' and clients' together.
    pub async fn connections_through(&self, compartment: &Compartment) -> u64 {
        let open = self.connections.lock().await.values().filter(|(_, reached, _)| reached == compartment).count();
        u64::try_from(open).unwrap_or(u64::MAX)
    }

    /// The remote civilization of the record `id`, if the civilization keeps
    /// connections to it: its record has an address.
    pub async fn remote(&self, id: CivilizationId) -> Option<Arc<Remote>> {
        self.remotes.lock().await.get(&id).cloned()
    }

    /// The remote civilization of the record `id`: the one the civilization has,
    /// or the one `begin` makes, kept from now. Looked for and kept in
    /// one step, so two that ask at once have the one remote.
    pub async fn keep_remote(&self, id: CivilizationId, begin: impl FnOnce() -> Arc<Remote>) -> Arc<Remote> {
        Arc::clone(self.remotes.lock().await.entry(id).or_insert_with(begin))
    }

    /// The remote civilization of the record `id` taken out of what is live,
    /// for whoever ends it: no use picks a connection of it from now.
    pub async fn drop_remote(&self, id: CivilizationId) -> Option<Arc<Remote>> {
        self.remotes.lock().await.remove(&id)
    }

    /// Every remote civilization taken out of what is live: the civilization is
    /// stopping.
    pub async fn drain_remotes(&self) -> Vec<Arc<Remote>> {
        self.remotes.lock().await.drain().map(|(_, remote)| remote).collect()
    }

    /// How many connections this civilization has open to the remote
    /// civilization's record of the ID now: those of its pool.
    pub async fn civilization_connections(&self, id: CivilizationId) -> u64 {
        self.remotes.lock().await.get(&id).map_or(0, |remote| remote.pool.size() as u64)
    }

    /// How many connections are open to each remote civilization's record,
    /// by ID, a record with none left out: one snapshot, for a list.
    pub async fn connections_to_civilizations(&self) -> HashMap<CivilizationId, u64> {
        self.remotes.lock().await.iter().map(|(id, remote)| (*id, remote.pool.size() as u64)).filter(|(_, connections)| *connections > 0).collect()
    }
}

/// A run's log out of `kept`, by `key` — `record` naming it as a
/// record. The rules, so a log is kept only while its record is:
///
/// 1. **A kept log is the one.** One in the map is handed back as it is.
/// 2. **A new one is kept first, then its record looked for.** None in
///    the map, a fresh one is kept, and only then is the store asked
///    whether the record is there. A record on record — or a store
///    that will not say — keeps it.
/// 3. **A record gone forgets it.** No record, and the log kept by
///    rule 2 is taken back out, if it is still the one kept, and
///    forgotten, so a writer that took it meanwhile keeps nothing on
///    it; the caller gets a log that keeps nothing, made fresh and
///    never kept. A deletion commits before its `end_log`, so either
///    that `end_log` finds the log rule 2 kept, or the store asked
///    after it is kept finds no record: none outlives its record.
async fn kept<B: RunBook + std::hash::Hash + Eq>(kept: &Mutex<HashMap<B, Arc<RunLog<B>>>>, logs: &Logs, store: &Store, key: B, record: Key) -> Arc<RunLog<B>> {
    // Rules 1 and 2.
    let log = {
        let mut kept = kept.lock().await;
        if let Some(log) = kept.get(&key) {
            return Arc::clone(log);
        }
        let log = Arc::new(RunLog::new(key));
        kept.insert(key, Arc::clone(&log));
        log
    };
    if on_record(store, record).await {
        return log;
    }
    // Rule 3.
    {
        let mut kept = kept.lock().await;
        if kept.get(&key).is_some_and(|found| Arc::ptr_eq(found, &log)) {
            kept.remove(&key);
        }
    }
    log.forget(logs).await;
    Arc::new(RunLog::gone(key))
}

/// Whether the record `key` names is on record; `true` when the store
/// will not say, so a store that fails forgets nothing.
async fn on_record(store: &Store, key: Key) -> bool {
    let Ok(mut conn) = store.acquire().await else {
        return true;
    };
    let found = match key {
        Key::Agent(id) => store::agents::by_id(&mut conn, id, false).await.map(|row| row.is_some()),
        Key::Tool(id) => store::tools::exists(&mut conn, id).await,
    };
    found.unwrap_or(true)
}
