//! The prefixes an agent's served tools are named under: assigned
//! once per run, kept while served, never two the same.
//!
//! A tool is named by its own server: a prefix is the tool's run's
//! name — its MCP server's `serverInfo.name`, folded to `[a-z0-9-]`
//! as [`fold`](diverge_sdk::shared::mcp::prefix::fold) folds it —
//! and nothing else is ever one. The rules:
//!
//! 1. **Assigned when the tool's run is first found up** in the
//!    agent's run, never before: a tool that has not run has told no
//!    name, and has no prefix.
//! 2. **Escalated while taken**: `name-2`, `name-3`, …, for a tool
//!    whose server names itself as one served already does. Tools are
//!    named in the order the agent is served them, so two of one name
//!    keep their numbers from one run of the agent to the next.
//! 3. **Kept until the tool leaves**, so a program that holds a name
//!    holds it for as long as the tool is there: a tool whose run
//!    ends and starts again under another name keeps the prefix it
//!    was first given.
//!
//! The exposed MCP name is `<prefix>_<name>`, and a call is routed by
//! its first `_`.

use std::collections::{HashMap, HashSet};

pub use diverge_sdk::shared::mcp::prefix::{SEPARATOR, exposed, split};

/// The prefixes of one run's served tools, by whatever the caller
/// keys a served tool by.
#[derive(Debug, Default)]
pub struct Registry<K> {
    assigned: HashMap<K, String>,
    taken: HashSet<String>,
}

impl<K: std::hash::Hash + Eq + Clone> Registry<K> {
    /// No tool served.
    pub fn new() -> Self {
        Registry {
            assigned: HashMap::new(),
            taken: HashSet::new(),
        }
    }

    /// The prefix the tool is served under, assigned now from `name`
    /// — its run's name, folded already — if it has none: the name, or
    /// the first `name-N` not taken.
    pub fn assign(&mut self, key: K, name: &str) -> String {
        if let Some(prefix) = self.assigned.get(&key) {
            return prefix.clone();
        }
        let base = name.to_string();
        let mut prefix = base.clone();
        let mut n = 2u64;
        while self.taken.contains(&prefix) {
            prefix = format!("{base}-{n}");
            n += 1;
        }
        self.taken.insert(prefix.clone());
        self.assigned.insert(key, prefix.clone());
        prefix
    }

    /// The prefix the tool is served under, if it is.
    pub fn prefix(&self, key: &K) -> Option<&str> {
        self.assigned.get(key).map(String::as_str)
    }

    /// The tool whose prefix this is, if any.
    pub fn owner(&self, prefix: &str) -> Option<&K> {
        self.assigned.iter().find(|(_, assigned)| assigned.as_str() == prefix).map(|(key, _)| key)
    }

    /// The tool leaves: its prefix is free for a newcomer.
    pub fn release(&mut self, key: &K) {
        if let Some(prefix) = self.assigned.remove(key) {
            self.taken.remove(&prefix);
        }
    }

    /// Every served tool and its prefix, in no order.
    pub fn all(&self) -> impl Iterator<Item = (&K, &str)> {
        self.assigned.iter().map(|(key, prefix)| (key, prefix.as_str()))
    }
}
