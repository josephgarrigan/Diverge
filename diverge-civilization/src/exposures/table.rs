//! What is exposed now, and what every tool's exposures came to.

use std::collections::HashMap;

use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::civilization::expose::{Door, Exposure};
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::containers::ToolKey;

/// The civilization's exposures: every `expose run` scope it holds, by the
/// provider and the path, and what each tool's entries came to at the
/// last [`sync`](super::sync). Nobody's record: what is here is gone
/// with the civilization, and made again from the records at its start.
#[derive(Debug, Default)]
pub struct Exposures {
    /// Held by a sync for its whole length: one at a time, the second
    /// reading the records the first left.
    pub(super) syncing: Mutex<()>,
    /// What is held, and what is shown.
    pub(super) state: Mutex<State>,
}

/// What [`Exposures`] keeps.
#[derive(Debug, Default)]
pub(super) struct State {
    /// Every scope held, by where it is open.
    pub held: HashMap<Slot, Held>,
    /// What each tool's entries came to, in the order of the entries:
    /// its template's, and then its own.
    pub shown: HashMap<ToolKey, Vec<Exposure>>,
    /// The next hold's number.
    pub next: u64,
    /// The provider picked for every entry that names none: see
    /// [`resolve`](super::wanted::resolve).
    pub picks: HashMap<Pick, Identity>,
    /// Whether a sync is owed after a pause: see rule 6 of
    /// [`sync`](super::sync). At most one is owed at a time.
    pub retrying: bool,
}

/// What a pick is of: one entry that names no provider, by its tool,
/// its door and its path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Pick {
    /// The tool.
    pub tool: ToolKey,
    /// The door.
    pub door: Door,
    /// The path.
    pub path: String,
}

/// Where an exposure is open: a path is one provider's, and one
/// identity's on it, which toward one provider is the civilization's own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Slot {
    /// The provider.
    pub provider: Identity,
    /// The path.
    pub path: String,
}

/// One scope held.
#[derive(Debug)]
pub(super) struct Held {
    /// Its number, which no other hold has had: what tells this hold
    /// from a later one of the same slot.
    pub id: u64,
    /// The tool its requests go to.
    pub tool: ToolKey,
    /// The door they go through.
    pub door: Door,
    /// Its whole URL.
    pub url: String,
    /// Sent `true` to end it: the task cancels the scope and reads it
    /// to its finish.
    pub stop: watch::Sender<bool>,
    /// The task that holds the scope and serves its requests.
    pub task: JoinHandle<()>,
}

impl Exposures {
    /// What the tool's exposures came to, in the order of its entries;
    /// empty for a tool that exposes nothing.
    pub async fn shown(&self, tool: ToolKey) -> Vec<Exposure> {
        self.state.lock().await.shown.get(&tool).cloned().unwrap_or_default()
    }

    /// Whether every exposure of the tool's is open, as the last
    /// [`sync`](super::sync) left it: rule 9 of
    /// [`expose`](diverge_sdk::civilization::expose). The first that is
    /// not, and why, in a sentence. A tool that exposes nothing is
    /// open in all of it.
    pub async fn green(&self, tool: ToolKey) -> Result<(), String> {
        let state = self.state.lock().await;
        let closed = state.shown.get(&tool).and_then(|shown| shown.iter().find_map(|exposure| exposure.closed.as_ref().map(|why| (exposure.path.clone(), why.clone()))));
        match closed {
            Some((path, why)) => Err(format!("its exposure at `{path}` is not open: {why}")),
            None => Ok(()),
        }
    }

    /// What every tool's exposures came to, for a list.
    pub async fn all_shown(&self) -> HashMap<ToolKey, Vec<Exposure>> {
        self.state.lock().await.shown.clone()
    }

    /// The hold numbered `id` ended by itself — its provider's
    /// connection gone, or the provider ending the scope: it is held
    /// no more, and its tool's exposure of that URL is shown closed,
    /// with `why`. A hold a sync ended is not told here: the sync
    /// writes what is shown itself. Nothing is opened in its place
    /// here: the hold asks for a sync, which does.
    pub(super) async fn ended(&self, id: u64, why: &str) {
        let mut state = self.state.lock().await;
        let Some(slot) = state.held.iter().find(|(_, held)| held.id == id).map(|(slot, _)| slot.clone()) else {
            return;
        };
        let Some(held) = state.held.remove(&slot) else {
            return;
        };
        if let Some(shown) = state.shown.get_mut(&held.tool) {
            for exposure in shown.iter_mut().filter(|exposure| exposure.url.as_deref() == Some(held.url.as_str())) {
                exposure.url = None;
                exposure.closed = Some(why.to_string());
            }
        }
    }
}
