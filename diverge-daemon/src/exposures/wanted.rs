//! What the records want exposed, now.

use std::collections::HashMap;

use diverge_sdk::daemon::agent_log::Identity;
use diverge_sdk::daemon::expose::{Door, Expose};
use rand::seq::IndexedRandom as _;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::table::Pick;
use crate::containers::ToolKey;
use crate::daemon::Daemon;
use crate::store::{self, agents, hash, tools};

/// One exposure the records name: whose it is, through which door, at
/// which path, and what it says of a provider. Nothing of it depends
/// on which providers are connected: it is the record's, whole.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    /// The tool.
    pub tool: ToolKey,
    /// The door.
    pub door: Door,
    /// The provider the entry names, if it names one.
    pub named: Option<Identity>,
    /// The tool's own provider — its template's, or its own — if it
    /// has one: what an entry naming none is opened on first.
    pub own: Option<Identity>,
    /// The path, by rule 2 of [`entries`].
    pub path: String,
}

/// One exposure the records want: an [`Entry`], with the provider it
/// is to be open on — or why no provider will do.
#[derive(Debug, Clone)]
pub(super) struct Wanted {
    /// The tool.
    pub tool: ToolKey,
    /// The door.
    pub door: Door,
    /// The provider, by [`resolve`]; or the reason there is none.
    pub provider: Result<Identity, String>,
    /// The path.
    pub path: String,
}

/// Every exposure the records name, each tool's in the order of its
/// entries, read on `conn` — a transaction's, where what it wrote is
/// to be counted. The rules, which are those of
/// [`expose`](diverge_sdk::daemon::expose):
///
/// 1. **Whose.** A tool's are its template's entries, in order, for
///    as long as the tool is on record: while an agent has it,
///    declared or listed, or a connect is open on it. Another daemon's
///    tool exposes nothing here.
/// 2. **The path.** The one the entry names; else the first
///    thirty-two characters of the hash of the door and of what names
///    the tool once and for all: its template and its owner — the
///    owning agent
///    by its template and its index, never its name, which changes.
pub(super) async fn entries(conn: &mut PgConnection) -> Result<Vec<Entry>, store::Error> {
    let mut all = Vec::new();
    let records = agents::all(conn).await?;
    for tool in tools::all(conn).await? {
        if tool.declared.expose.is_empty() {
            continue;
        }
        let owner = match tool.owner_agent {
            None => json!("template"),
            Some(id) => match records.iter().find(|agent| agent.id == id) {
                Some(agent) => json!({ "agent": { "template": agent.template, "index": agent.index } }),
                // Its agent is gone, and it with it.
                None => continue,
            },
        };
        let own = tool.declared.provider.as_ref().map(|provider| provider.identity.clone());
        let named = json!({ "template": tool.template, "owner": owner });
        for entry in &tool.declared.expose {
            all.push(entry_of(tool.id, entry, own.clone(), &named)?);
        }
    }
    Ok(all)
}

/// One entry of `tool`'s, with its path by rule 2 of [`entries`]:
/// `own` the tool's own provider, and `named` what names the tool
/// once and for all.
fn entry_of(tool: ToolKey, entry: &Expose, own: Option<Identity>, named: &Value) -> Result<Entry, store::Error> {
    let path = match &entry.path {
        Some(path) => path.clone(),
        None => {
            let whole = hash::template_id(&json!({ "door": entry.door, "tool": named })).map_err(store::Error::Json)?;
            whole.chars().take(32).collect()
        }
    };
    Ok(Entry {
        tool,
        door: entry.door,
        named: entry.provider.clone(),
        own,
        path,
    })
}

/// Every provider that is connected and offers `expose`, now, in the
/// order of the daemon's record.
pub(super) async fn exposing(daemon: &Daemon) -> Vec<Identity> {
    let mut exposing = Vec::new();
    for identity in daemon.providers.identities() {
        if daemon.live.capabilities(&identity).await.is_some_and(|info| info.capabilities.expose.is_some()) {
            exposing.push(identity);
        }
    }
    exposing
}

/// The provider `entry` is to be open on, among `exposing`, with the
/// picks made before in `picks`. The rules:
///
/// 1. **A provider named is the only one.** Where it is connected and
///    offers `expose`, it; where it is not, or does not, none, and no
///    other is taken in its place.
/// 2. **None named: picked once.** The pick made before for this
///    tool, door and path, for as long as that provider is connected
///    and offers `expose`. It is kept here and on no record: it is
///    made anew by a daemon started again.
/// 3. **None named, and no pick that stands: picked now.** The tool's
///    own provider, where it is connected and offers `expose`; else
///    one at random among those that are and do. The pick is kept, by
///    rule 2. None that is and does: none, and no pick is kept.
pub(super) fn resolve(entry: &Entry, exposing: &[Identity], picks: &mut HashMap<Pick, Identity>) -> Wanted {
    let provider = match &entry.named {
        // Rule 1.
        Some(named) if exposing.contains(named) => Ok(named.clone()),
        Some(named) => Err(format!("the provider {named} is not connected, or does not expose")),
        None => {
            let key = Pick {
                tool: entry.tool,
                door: entry.door,
                path: entry.path.clone(),
            };
            // Rule 2.
            let standing = picks.get(&key).filter(|picked| exposing.contains(picked)).cloned();
            // Rule 3.
            let picked = standing.or_else(|| entry.own.as_ref().filter(|own| exposing.contains(own)).cloned()).or_else(|| exposing.choose(&mut rand::rng()).cloned());
            match picked {
                Some(picked) => {
                    picks.insert(key, picked.clone());
                    Ok(picked)
                }
                None => {
                    picks.remove(&key);
                    Err("no connected provider exposes".to_string())
                }
            }
        }
    };
    Wanted {
        tool: entry.tool,
        door: entry.door,
        provider,
        path: entry.path.clone(),
    }
}

/// Every exposure the records want, each on its provider by
/// [`resolve`]: the records read now, the providers as they are
/// connected now, and the picks kept. A pick of an entry that is no
/// more is forgotten.
pub(super) async fn wanted(daemon: &Daemon) -> Result<Vec<Wanted>, store::Error> {
    let exposing = exposing(daemon).await;
    let entries = {
        let mut conn = daemon.store.acquire().await?;
        entries(&mut conn).await?
    };
    let mut state = daemon.exposures.state.lock().await;
    state.picks.retain(|pick, _| entries.iter().any(|entry| entry.tool == pick.tool && entry.door == pick.door && entry.path == pick.path));
    Ok(entries.iter().map(|entry| resolve(entry, &exposing, &mut state.picks)).collect())
}
