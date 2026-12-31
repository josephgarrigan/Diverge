//! Making what is exposed what the records want.

use std::sync::Arc;

use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::provider::endpoints::expose::run::client::execute::{self as run, ExecuteError};
use diverge_sdk::provider::endpoints::expose::run::client::request;
use diverge_sdk::provider::endpoints::expose::url::client::execute as url;
use futures_util::future::join_all;
use tokio::sync::{Mutex, watch};

use super::serve;
use super::table::{Held, Slot, State};
use super::wanted::{Wanted, wanted};
use crate::civilization::{Civilization, Kind};
use crate::containers::ToolKey;

/// Make the scopes held the scopes the records want, and what every
/// tool shows what each of its entries came to; and return once that is
/// so for `tools`, or, with `None`, for every tool.
///
/// It is called wherever what is wanted, or what may be opened, may
/// have changed: the civilization started; a provider connected, or gone; an
/// agent created, or a tool attached to it or detached from it, which may
/// make a tool and may leave one nothing has; an authorizer named; an
/// agent deleted; a tool removed; an exposure ended by itself. So an exposure is held for as long as its tool has it,
/// and asked for again whenever it may be had. The rules:
///
/// 1. **What is wanted is read anew**, from the records and from which
///    providers are connected now: see [`wanted`]. One reading at a
///    time, so that the last one written down is the last one read, and
///    nothing is asked of a provider meanwhile. What a tool shows is
///    written at once: an entry that is not open yet is closed until it
///    is.
/// 2. **One at a time on one provider, and every provider beside the
///    others.** What is held on a provider is made what is wanted there
///    by one task at a time, which begins from the last reading. So a
///    provider that does not answer holds up its own exposures and
///    nobody else's.
/// 3. **What is held and wanted no more is ended first**: its task
///    cancels the scope and reads it to its finish, which is waited
///    for, so that the provider has let the path go before anything
///    asks for it again.
/// 4. **What is wanted and held stays held.** A scope held for the
///    same tool through the same door at the same place is left as it
///    is, its requests in flight with it.
/// 5. **What is wanted and not held is opened**: the provider's base
///    URL asked, then the scope. One that does not open is shown
///    closed, with the reason — rule 6 of
///    [`expose`](diverge_sdk::civilization::expose) — and its tool is
///    started by nothing until it is open, by rule 9. A place another tool's
///    exposure of the civilization's holds is not asked for: it is shown
///    closed, as the provider's `AlreadyExposed` would have it.
/// 6. **Nothing is retried by a clock, but a path the provider says
///    is exposed already.** What did not open is asked
///    for again at the next sync, which whatever may have changed it
///    asks for. The one exception: the provider answering that the
///    path is already exposed for this civilization. A scope let go on
///    one connection may be released there after the path is asked
///    for on another, so that answer may be a moment old; one sync
///    is owed after the pause every supervisor here takes, and at
///    most one is owed at a time.
/// 7. **The tools' list is told**, whenever what is shown is written.
/// 8. **Only the providers `tools` are on are waited for**: those where
///    one of them is wanted, and those where one of them is held. The
///    others are seen to all the same, by nobody waited for.
pub async fn sync(civilization: &Arc<Civilization>, tools: Option<&[ToolKey]>) {
    let concerned = |tool: &ToolKey| tools.is_none_or(|tools| tools.contains(tool));
    // Rule 1.
    let settling: Vec<(Arc<Mutex<()>>, Identity, bool)> = {
        let _one = civilization.exposures.reading.lock().await;
        let Ok(wanted) = wanted(civilization).await else {
            return;
        };
        let mut state = civilization.exposures.state.lock().await;
        state.plan(wanted);
        let State { wanted, held, providers, .. } = &mut *state;
        providers
            .iter()
            .map(|(provider, turn)| {
                // Rule 8.
                let waited = wanted.iter().any(|want| want.provider.as_ref() == Ok(provider) && concerned(&want.tool))
                    || held.iter().any(|(slot, held)| slot.provider == *provider && concerned(&held.tool));
                (Arc::clone(turn), provider.clone(), waited)
            })
            .collect()
    };
    civilization.live.changed(Kind::Tools);
    // Rule 2: each on a task of its own, which goes on where the caller
    // does not.
    let mut waited = Vec::new();
    for (turn, provider, wait) in settling {
        let civilization = Arc::clone(civilization);
        let task = tokio::spawn(async move {
            let _one = turn.lock().await;
            settle(&civilization, &provider).await;
        });
        if wait {
            waited.push(task);
        }
    }
    join_all(waited).await;
}

/// Rules 3 to 7 of [`sync`] on one provider, for whoever has its turn.
async fn settle(civilization: &Arc<Civilization>, provider: &Identity) {
    // Rule 3.
    let (wanted, stale) = {
        let mut state = civilization.exposures.state.lock().await;
        let wanted: Vec<Wanted> = state.wanted.iter().filter(|want| want.provider.as_ref() == Ok(provider)).cloned().collect();
        let gone: Vec<Slot> = state
            .held
            .iter()
            .filter(|(slot, held)| slot.provider == *provider && !wanted.iter().any(|want| kept(want, slot, held)))
            .map(|(slot, _)| slot.clone())
            .collect();
        let stale: Vec<Held> = gone.iter().filter_map(|slot| state.held.remove(slot)).collect();
        (wanted, stale)
    };
    for held in stale {
        held.stop.send_replace(true);
        let _ = held.task.await;
    }
    let mut again = false;
    for want in &wanted {
        let slot = Slot {
            provider: provider.clone(),
            path: want.path.clone(),
        };
        let standing = civilization.exposures.state.lock().await.held.get(&slot).map(|held| kept(want, &slot, held));
        let closed = match standing {
            // Rule 4: its plan shows it open.
            Some(true) => continue,
            Some(false) => Closed::now("another exposure of this civilization's has that path on the provider".to_string()),
            // Rule 5.
            None => match open(civilization, want, slot).await {
                Ok(()) => {
                    // Rule 7.
                    civilization.live.changed(Kind::Tools);
                    continue;
                }
                Err(closed) => closed,
            },
        };
        again |= closed.again;
        civilization.exposures.state.lock().await.show(want, Err(closed.why));
        // Rule 7.
        civilization.live.changed(Kind::Tools);
    }
    // Rule 6: one sync owed, after the pause.
    if again && !std::mem::replace(&mut civilization.exposures.state.lock().await.retrying, true) {
        let civilization = Arc::clone(civilization);
        tokio::spawn(async move {
            tokio::time::sleep(crate::containers::eager::RETRY).await;
            civilization.exposures.state.lock().await.retrying = false;
            // On a task of its own, as every sync nothing waits for.
            sync_soon(&civilization);
        });
    }
}

/// Why an exposure did not open, and whether it is asked for again
/// after the pause: rule 6 of [`sync`].
struct Closed {
    /// Why, in a sentence.
    why: String,
    /// Whether the provider said the path is exposed already.
    again: bool,
}

impl Closed {
    /// Closed for good, until the next sync.
    fn now(why: String) -> Closed {
        Closed { why, again: false }
    }
}

/// [`sync`], on a task of its own: for where what is wanted changed
/// and nothing waits to read what it came to — a provider's
/// connection made. Nothing awaits
/// it: the lists are told when it is done.
pub fn sync_soon(civilization: &Arc<Civilization>) {
    let civilization = Arc::clone(civilization);
    tokio::spawn(async move { sync(&civilization, Some(&[])).await });
}

/// Whether `held`, at `slot`, is the scope `want` wants: the same
/// place, the same tool, the same door.
pub(super) fn kept(want: &Wanted, slot: &Slot, held: &Held) -> bool {
    want.provider.as_ref().is_ok_and(|provider| *provider == slot.provider) && want.path == slot.path && want.tool == held.tool && want.door == held.door
}

/// Rule 5: open `want` at `slot`, hold it, and show it open; or why it
/// did not open.
async fn open(civilization: &Arc<Civilization>, want: &Wanted, slot: Slot) -> Result<(), Closed> {
    let handle = civilization.live.provider(&slot.provider).await.map_err(|down| Closed::now(format!("the provider {} is not connected: {down}", slot.provider)))?;
    let base = url::execute(&handle).await.map_err(|error| Closed::now(format!("the provider's URL could not be asked: {error}")))?;
    let exposing = run::execute(&handle, &request::Frame { path: slot.path.clone() }).await.map_err(|error| match error {
        ExecuteError::AlreadyExposed => Closed { why: "the provider already exposes that path for this civilization".to_string(), again: true },
        ExecuteError::Unsupported => Closed::now("the provider does not expose".to_string()),
        ExecuteError::Provider(error) => Closed::now(format!("the provider refused the path: {}", error.0)),
        other => Closed::now(format!("the exposure could not be opened: {other}")),
    })?;
    let url = format!("{base}/{}", slot.path);
    let (stop, stopped) = watch::channel(false);
    let mut state = civilization.exposures.state.lock().await;
    state.next += 1;
    let id = state.next;
    let task = tokio::spawn(serve::hold(Arc::clone(civilization), id, want.tool, want.door, exposing, stopped));
    state.held.insert(
        slot,
        Held {
            id,
            tool: want.tool,
            door: want.door,
            url: url.clone(),
            stop,
            task,
        },
    );
    state.show(want, Ok(url));
    Ok(())
}
