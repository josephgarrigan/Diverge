//! The tools one run is served.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::watch;

use super::Registry;
use crate::containers::{Guard, Inflight, ToolKey};

/// What a served tool is, which decides how it is deployed and what
/// its run goes down with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A lazy tool that is the agent's alone, its image's scope
    /// `instance`: the one kind that may mount the agent's files, and
    /// that goes down with the agent's container where it does.
    Own,
    /// A lazy tool the agent shares with whoever else has it, its
    /// image's scope `template`.
    Shared,
    /// An eager tool, of either scope: kept by the daemon while
    /// anything has it.
    Eager,
    /// Another daemon's tool: nothing is run for it here, and its run
    /// is the connect this daemon holds on it.
    Remote,
}

impl Kind {
    /// What a tool of this daemon is, by its image's mode and scope.
    pub fn of(tool: &crate::store::tools::Tool) -> Kind {
        if tool.is_eager() {
            Kind::Eager
        } else if tool.own() {
            Kind::Own
        } else {
            Kind::Shared
        }
    }
}

/// How an agent has a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// Its program declared the tool's template at its registration.
    Declared,
    /// Its record lists the tool's template.
    Listed,
}

/// One served tool, by its row, whose run — up or not, and a new one
/// after every end — is the live set's to find. Whatever it is, it is
/// deployed with the agent — at the agent's start, and again before a
/// message is delivered where it has gone down — and an exchange that
/// finds it down all the same starts it.
#[derive(Debug)]
pub struct Entry {
    /// The tool template it is made from, by id.
    pub template: String,
    /// What it is: see [`Kind`].
    pub kind: Kind,
    /// Whether the agent's last registration declared it.
    pub declared: bool,
    /// Whether the agent's record lists it.
    pub listed: bool,
    /// The agent's tool calls and resource reads into it that are
    /// unanswered: its own program's, and those made as it on a
    /// connect. What refuses its being taken from the agent's record:
    /// rule 4 of [`Served`].
    calls: Arc<Inflight>,
    /// Whether it is being taken from the agent: rule 4.
    leaving: bool,
}

impl Entry {
    /// What deploys it at the agent's start, by how the agent has it:
    /// a tool its program declares is the registration's, whether or
    /// not its record lists it too.
    pub fn declared_first(&self) -> How {
        if self.declared { How::Declared } else { How::Listed }
    }
}

/// The tools one run is served, in the order it was given them, each
/// under its prefix once it has one, the revision
/// every listener announces the merged lists by when the set changes,
/// and the word to the daemon's own relay of the tools' notifications
/// whenever the set or a served tool's run changed. The rules:
///
/// 1. **A tool is served before it is named.** It is put in the set
///    with no prefix, since its name is its own server's and it may
///    not have run: nothing lists it and no call finds it until it is
///    named.
/// 2. **It is named when its run is found up** — [`name`](Self::name),
///    by its run's name — by whoever finds it: an exchange that looks
///    its run up, or the pass that follows the deploying of every tool
///    the agent is served. Every such finder goes over the set in its
///    order, so tools of one name take their numbers in that order.
/// 3. **Naming is the change the listeners hear.** The merged lists
///    gain what the tool lists at that moment, and not when it was put
///    in the set.
/// 4. **An agent has a tool one way, the other, or both**, and is
///    served it once. It leaves the set when neither holds. One the
///    agent's record lists is taken from it only while the agent has
///    no call and no read unanswered in it: [`leave`](Self::leave)
///    refuses otherwise, and from a leave that is allowed until
///    [`left`](Self::left) or [`stay`](Self::stay) the tool admits no
///    new call of the agent's — [`enter`](Self::enter) finds none — so
///    that none begins on a tool being taken away.
pub struct Served {
    registry: Registry<ToolKey>,
    entries: HashMap<ToolKey, Entry>,
    /// The keys of `entries`, in the order they were first put in.
    order: Vec<ToolKey>,
    /// Bumped at every change of the set: what every notification
    /// stream announces both merged lists by. A watch, so no listener can
    /// fall behind it, and any number of changes is one wake.
    revision: watch::Sender<u64>,
    /// Bumped at every change of the set and every start of a served
    /// tool's run: what the notifications relay keeps in step with.
    generation: watch::Sender<u64>,
}

impl Default for Served {
    fn default() -> Self {
        Served::new()
    }
}

impl Served {
    /// Nothing served.
    pub fn new() -> Self {
        Served {
            registry: Registry::new(),
            entries: HashMap::new(),
            order: Vec::new(),
            revision: watch::channel(0).0,
            generation: watch::channel(0).0,
        }
    }

    /// Serve the tool, not yet named, the agent having it as `how`
    /// says. One served already keeps its prefix, its place, and the
    /// other way the agent has it, and is of `kind` from now.
    pub fn insert(&mut self, key: ToolKey, template: &str, kind: Kind, how: How) {
        let entry = match self.entries.get_mut(&key) {
            Some(entry) => entry,
            None => {
                self.order.push(key);
                self.entries.entry(key).or_insert(Entry {
                    template: template.to_string(),
                    kind,
                    declared: false,
                    listed: false,
                    calls: Arc::new(Inflight::new()),
                    leaving: false,
                })
            }
        };
        entry.kind = kind;
        match how {
            How::Declared => entry.declared = true,
            How::Listed => entry.listed = true,
        }
    }

    /// Put the set in `order`: the tools the agent has, in the order
    /// it came to have them, which is the order tools of one name take
    /// their numbers in — rule 2 — whichever of them was put in the
    /// set first. A served tool `order` does not name keeps its place
    /// after those it does. A tool named already keeps its name.
    pub fn arrange(&mut self, order: &[ToolKey]) {
        let mut arranged: Vec<ToolKey> = order.iter().copied().filter(|key| self.entries.contains_key(key)).collect();
        arranged.dedup();
        for key in &self.order {
            if !arranged.contains(key) {
                arranged.push(*key);
            }
        }
        self.order = arranged;
    }

    /// The agent's registration declared the tools in `keep` and no
    /// others: every other served tool is declared no more, and one
    /// the agent's record does not list leaves the set. What left.
    pub fn undeclare_except(&mut self, keep: &[ToolKey]) -> Vec<ToolKey> {
        let mut left = Vec::new();
        for key in self.order.clone() {
            if keep.contains(&key) {
                continue;
            }
            let Some(entry) = self.entries.get_mut(&key) else {
                continue;
            };
            entry.declared = false;
            if !entry.listed {
                self.remove(key);
                left.push(key);
            }
        }
        left
    }

    /// Rule 4: the agent's record is to list the tool no more. Whether
    /// that is allowed now: `false` where the agent has a call or a
    /// read unanswered in it, and nothing is changed. Allowed, the tool
    /// admits no new call until [`left`](Self::left) or
    /// [`stay`](Self::stay) says how the taking came out. A tool that
    /// is not served is allowed, and nothing. So is one the agent's
    /// program declares: the agent is served it after as before, so
    /// its calls are neither counted nor held back.
    pub fn leave(&mut self, key: ToolKey) -> bool {
        let Some(entry) = self.entries.get_mut(&key) else {
            return true;
        };
        if entry.declared {
            return true;
        }
        if entry.calls.is_busy() {
            return false;
        }
        entry.leaving = true;
        true
    }

    /// Rule 4: the taking [`leave`](Self::leave) allowed was made. The
    /// tool is listed no more, and leaves the set unless the agent's
    /// program declares it, when it is served still. Whether it left.
    pub fn left(&mut self, key: ToolKey) -> bool {
        let Some(entry) = self.entries.get_mut(&key) else {
            return false;
        };
        entry.leaving = false;
        entry.listed = false;
        if entry.declared {
            return false;
        }
        self.remove(key);
        true
    }

    /// Rule 4: the taking [`leave`](Self::leave) allowed was not made.
    /// The tool is as it was.
    pub fn stay(&mut self, key: ToolKey) {
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.leaving = false;
        }
    }

    /// Rule 4: one call or read of the agent's begins in the tool,
    /// counted until the guard is dropped. `None` for a tool that is
    /// not served, or is being taken: there is none to ask.
    pub fn enter(&self, key: ToolKey) -> Option<Guard> {
        let entry = self.entries.get(&key)?;
        (!entry.leaving).then(|| entry.calls.enter())
    }

    /// Rule 2: name the served tool by its run's `name`, folded
    /// already, where it has no prefix yet; the prefix it is served
    /// under, or `None` where it is not served. Rule 3: a tool named
    /// now is the set's change.
    pub fn name(&mut self, key: ToolKey, name: &str) -> Option<String> {
        if !self.entries.contains_key(&key) {
            return None;
        }
        if let Some(prefix) = self.registry.prefix(&key) {
            return Some(prefix.to_string());
        }
        let prefix = self.registry.assign(key, name);
        self.changed();
        Some(prefix)
    }

    /// A served tool's run started: the relay of the tools'
    /// notifications is told to look again.
    pub fn started(&self) {
        self.bump();
    }

    /// The tool leaves: its prefix is free, and its place.
    pub fn remove(&mut self, key: ToolKey) -> Option<Entry> {
        let entry = self.entries.remove(&key);
        if entry.is_some() {
            self.order.retain(|placed| *placed != key);
            self.registry.release(&key);
            self.changed();
        }
        entry
    }

    /// The entry for the tool, if served.
    pub fn entry(&self, key: ToolKey) -> Option<&Entry> {
        self.entries.get(&key)
    }

    /// Every served tool, by key, in the order the run was given
    /// them, named or not.
    pub fn keys(&self) -> Vec<ToolKey> {
        self.order.clone()
    }

    /// Every lazy tool that is the agent's alone, in no order: those
    /// among them that mount the agent's files go down with the
    /// agent's container.
    pub fn own(&self) -> Vec<ToolKey> {
        self.of(Kind::Own)
    }

    /// Every eager tool, in no order.
    pub fn eager(&self) -> Vec<ToolKey> {
        self.of(Kind::Eager)
    }

    /// Every served tool of the kind, in no order.
    fn of(&self, kind: Kind) -> Vec<ToolKey> {
        self.entries.iter().filter(|(_, entry)| entry.kind == kind).map(|(key, _)| *key).collect()
    }

    /// The tool's prefix, once it is named.
    pub fn prefix(&self, key: ToolKey) -> Option<String> {
        self.registry.prefix(&key).map(str::to_string)
    }

    /// The tool a prefix belongs to.
    pub fn owner(&self, prefix: &str) -> Option<ToolKey> {
        self.registry.owner(prefix).copied()
    }

    /// Every change of the set from now on: what a notification stream
    /// announces both merged lists by.
    pub fn revision(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }

    /// Every change of the set, and every start of a served tool's
    /// run, from now on: what the relay of the tools' notifications
    /// keeps in step with.
    pub fn generation(&self) -> watch::Receiver<u64> {
        self.generation.subscribe()
    }

    /// The set changed: the revision bumps, and every listener announces
    /// that the merged tool list and resource list changed; the relay is
    /// told too.
    fn changed(&self) {
        self.revision.send_modify(|revision| *revision = revision.wrapping_add(1));
        self.bump();
    }

    /// The relay is told to look again.
    fn bump(&self) {
        self.generation.send_modify(|generation| *generation = generation.wrapping_add(1));
    }
}
