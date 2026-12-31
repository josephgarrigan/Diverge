//! What is exposed now, and what every tool's exposures came to.

use std::collections::HashMap;
use std::sync::Arc;

use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::civilization::expose::{Door, Exposure};
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use super::sync::kept;
use super::wanted::Wanted;
use crate::containers::ToolKey;

/// The civilization's exposures: every `expose run` scope it holds, by the
/// provider and the path, and what each tool's entries came to at the
/// last [`sync`](super::sync). Nobody's record: what is here is gone
/// with the civilization, and made again from the records at its start.
#[derive(Debug, Default)]
pub struct Exposures {
    /// Held by a sync while it reads what is wanted and writes it
    /// down: rule 1 of [`sync`](super::sync).
    pub(super) reading: Mutex<()>,
    /// What is held, and what is shown.
    pub(super) state: Mutex<State>,
}

/// What [`Exposures`] keeps.
#[derive(Debug, Default)]
pub(super) struct State {
    /// What the records wanted at the last reading.
    pub wanted: Vec<Wanted>,
    /// Every provider something is wanted on, held on, or being opened
    /// or ended on, and the turn whoever does so there holds: rule 2 of
    /// [`sync`](super::sync).
    pub providers: HashMap<Identity, Arc<Mutex<()>>>,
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

impl State {
    /// `wanted`, just read, written down, with what every tool shows of
    /// it: an entry that is held, its URL; one that is not, closed, with
    /// the reason it had, where it had one on the same provider.
    pub fn plan(&mut self, wanted: Vec<Wanted>) {
        let mut shown: HashMap<ToolKey, Vec<Exposure>> = HashMap::new();
        for want in &wanted {
            let came = match &want.provider {
                Err(why) => Err(why.clone()),
                Ok(provider) => {
                    let held = self.held.iter().find(|(slot, held)| kept(want, slot, held)).map(|(_, held)| held.url.clone());
                    let before = || {
                        let before = self.shown.get(&want.tool)?.iter().find(|shown| shown.door == want.door && shown.path == want.path && shown.provider.as_ref() == Some(provider))?;
                        before.closed.clone()
                    };
                    held.ok_or_else(|| before().unwrap_or_else(|| "it is being opened".to_string()))
                }
            };
            shown.entry(want.tool).or_default().push(Exposure {
                door: want.door,
                provider: want.provider.clone().ok(),
                path: want.path.clone(),
                url: came.clone().ok(),
                closed: came.err(),
            });
        }
        self.shown = shown;
        self.wanted = wanted;
        // A turn somebody has, or waits for, is held by them too.
        let State { wanted, held, providers, .. } = self;
        providers.retain(|provider, turn| Arc::strong_count(turn) > 1 || held.keys().any(|slot| slot.provider == *provider));
        for provider in wanted.iter().filter_map(|want| want.provider.as_ref().ok()) {
            providers.entry(provider.clone()).or_default();
        }
    }

    /// What `want` came to, shown: its URL, or why it is closed. Nothing
    /// where it is wanted no more, or on another provider by now.
    pub fn show(&mut self, want: &Wanted, came: Result<String, String>) {
        let shown = self.shown.get_mut(&want.tool).into_iter().flatten();
        for exposure in shown.filter(|shown| shown.door == want.door && shown.path == want.path && shown.provider.as_ref() == want.provider.as_ref().ok()) {
            exposure.url = came.clone().ok();
            exposure.closed = came.clone().err();
        }
    }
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
    /// wrote what is shown itself. Nothing is opened in its place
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
