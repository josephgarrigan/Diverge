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
    /// `instance`.
    Own,
    /// A lazy tool the agent shares with whoever else has it, its
    /// image's scope `template`.
    Shared,
    /// An eager tool, of either scope: kept by the civilization while
    /// anything has it.
    Eager,
}

impl Kind {
    /// What a tool is, by its image's mode and scope.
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
    /// The agent's tool calls and resource reads into it that are
    /// unanswered: its own program's, and those made as it on a
    /// connect. What refuses its being taken from the agent's record:
    /// rule 4 of [`Served`].
    calls: Arc<Inflight>,
    /// The taking of it from the agent that was last allowed, and is
    /// still undecided while its [`Leaving`] is held: rule 4.
    leaving: Option<watch::Receiver<()>>,
}

/// A taking of tools from an agent that is allowed and not yet decided:
/// rule 4 of [`Served`]. Dropped, however the taking ends, it lets the
/// calls that wait look again: the tools are gone where it was made,
/// and served as before where it was not.
#[derive(Debug)]
pub struct Leaving(#[allow(dead_code)] watch::Sender<()>);

/// What beginning a call or a read in a tool came to.
pub enum Entered {
    /// It has begun, and is counted until this is dropped.
    In(Guard),
    /// The tool is being taken from the agent: whether it is, is decided
    /// when this ends. See [`decided`].
    Leaving(watch::Receiver<()>),
    /// The agent is not served the tool: there is none to ask.
    None,
}

/// Waits until the taking `leaving` tells of is decided.
pub async fn decided(mut leaving: watch::Receiver<()>) {
    while leaving.changed().await.is_ok() {}
}

/// The tools one run is served, in the order it was given them, each
/// under its prefix once it has one, the revision
/// every listener announces the merged lists by when the set changes,
/// and the word to the civilization's own relay of the tools' notifications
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
/// 4. **An agent is served a tool once**, in the order it came to have
///    them: its template's first, as the template lists them. One of its
///    template's never leaves the set. One attached is taken from it only
///    while the agent has
///    no call and no read unanswered in it, and several are taken
///    together or not at all: [`leave`](Self::leave) refuses otherwise.
///    From a leave that is allowed until its [`Leaving`] is dropped, a
///    new call of the agent's in one of them waits —
///    [`enter`](Self::enter) — so that none begins on a tool being
///    taken away, and none is refused for a taking that is not made.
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

    /// Serve the tool, not yet named. One served already keeps its prefix
    /// and its place, and is of `kind` from now.
    pub fn insert(&mut self, key: ToolKey, template: &str, kind: Kind) {
        let entry = match self.entries.get_mut(&key) {
            Some(entry) => entry,
            None => {
                self.order.push(key);
                self.entries.entry(key).or_insert(Entry {
                    template: template.to_string(),
                    kind,
                    calls: Arc::new(Inflight::new()),
                    leaving: None,
                })
            }
        };
        entry.kind = kind;
    }

    /// Rule 4: `tools`, each attached, are to be the agent's no more. The ones
    /// the agent has a call or a read unanswered in are the error, and
    /// nothing is changed. Where there are none, the taking is allowed:
    /// from this same instant until what is handed back is dropped, a
    /// call or a read of the agent's in any of them waits. A tool that
    /// is not served is allowed, and nothing.
    pub fn leave(&mut self, tools: &[ToolKey]) -> Result<Leaving, Vec<ToolKey>> {
        let taken: Vec<ToolKey> = tools.iter().copied().filter(|key| self.entries.contains_key(key)).collect();
        let using: Vec<ToolKey> = taken.iter().copied().filter(|key| self.entries.get(key).is_some_and(|entry| entry.calls.is_busy())).collect();
        if !using.is_empty() {
            return Err(using);
        }
        let (leaving, decided) = watch::channel(());
        for key in taken {
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.leaving = Some(decided.clone());
            }
        }
        Ok(Leaving(leaving))
    }

    /// Rule 4: the taking [`leave`](Self::leave) allowed was made. Each
    /// of `tools` leaves the set. Those that left.
    pub fn left(&mut self, tools: &[ToolKey]) -> Vec<ToolKey> {
        tools.iter().copied().filter(|key| self.remove(*key).is_some()).collect()
    }

    /// Rule 4: one call or read of the agent's begins in the tool,
    /// counted until the guard is dropped.
    pub fn enter(&self, key: ToolKey) -> Entered {
        let Some(entry) = self.entries.get(&key) else {
            return Entered::None;
        };
        match &entry.leaving {
            // Its sender is there: the taking is not decided.
            Some(decided) if decided.has_changed().is_ok() => Entered::Leaving(decided.clone()),
            _ => Entered::In(entry.calls.enter()),
        }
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
