//! The providers a container may run on.

use std::cmp::Reverse;
use std::sync::Arc;

use diverge_sdk::civilization::agent_log::Identity;
use tokio::task::JoinHandle;

use super::capable::{self, Needs};
use super::images;
use crate::civilization::Civilization;

/// Why no provider could be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoProvider {
    /// No provider is connected.
    None,
    /// No connected provider's capabilities hold out what the run
    /// needs: what the last one asked lacked.
    NoneCapable(String),
    /// No capable provider can source the run's image: why, in a
    /// sentence, see [`capable::registry`] and [`candidates`].
    NoSource(String),
}

impl NoProvider {
    /// What a provider's capabilities lacked, where that is why: the
    /// sentence the civilization's `unsupported` error carries.
    pub fn unsupported(&self) -> Option<&str> {
        match self {
            NoProvider::NoneCapable(what) => Some(what),
            NoProvider::None | NoProvider::NoSource(_) => None,
        }
    }

    /// Why the run's image cannot be sourced, where that is why: the
    /// sentence the civilization's `no_source` error carries.
    pub fn no_source(&self) -> Option<&str> {
        match self {
            NoProvider::NoSource(what) => Some(what),
            NoProvider::None | NoProvider::NoneCapable(_) => None,
        }
    }
}

impl std::fmt::Display for NoProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoProvider::None => f.write_str("no provider is connected"),
            NoProvider::NoneCapable(what) => write!(f, "no connected provider can run it: {what}"),
            NoProvider::NoSource(what) => write!(f, "no connected provider can source the image: {what}"),
        }
    }
}

/// The providers a container may run on, in the order to try them:
/// every provider with a record that is connected now, whose
/// capabilities let it run containers and which is able to source the
/// run's image, the one with the most room for the run first —
/// see below — and a start that fails on one goes on to the next.
/// Nothing names a provider for a container: the civilization always
/// chooses.
///
/// # The most room first
///
/// The candidates are sorted by the room their last
/// capacity answer holds for the run — [`capable::headroom`], the
/// scarcer of memory and disk, in runs' worth — greatest first, so
/// that runs land where they fit best and spread as room is used;
/// the record's order breaks ties; a provider that has not answered
/// its capacity yet comes last. A provider short of room by its last
/// answer is sorted after every one with room and is STILL tried:
/// the answer may be up to a poll old, and the provider's own refusal
/// is the one that counts.
///
/// # Registries before the store, and nothing waited for needlessly
///
/// A provider sources the image from a listed registry a reference
/// names, which the cached info answers at once, or from a client
/// image store that holds it — its own, or another's the civilization
/// supplies from — which only an ask of every store-keeping provider
/// answers. So the ask is SPAWNED first, before any judging, and
/// AWAITED only when it is needed: every connected provider is judged
/// by its capabilities ([`capable::check`]) and then by the registry
/// test ([`capable::registry`]), and when any capable provider
/// passes the registry test, the candidates are exactly those and
/// the ask is left to run out on its own — its answers still fill
/// the civilization's memory of who holds what. Only when no capable
/// provider lists a registry does the chooser wait for the ask, and
/// then every capable provider is a candidate when some store holds
/// the image, or none is. A provider with the image in its own store
/// loses nothing by this: chosen on its registry, it still runs the
/// image from the store, since the provider looks there first.
///
/// # What is refused, and why
///
/// Nothing connected is [`NoProvider::None`]; nothing left
/// is [`NoProvider::NoSource`] when some capable provider was stopped
/// by the image alone, else [`NoProvider::NoneCapable`].
pub async fn candidates(civilization: &Arc<Civilization>, needs: &Needs) -> Result<Vec<Identity>, NoProvider> {
    let asked = needs.image.as_ref().map(|image| {
        let civilization = Arc::clone(civilization);
        let image = image.clone();
        tokio::spawn(async move {
            let reach = images::Reach::Full { except: None };
            let Some(source) = images::locate(&civilization, &image, reach, &[], images::Wanted::Any).await else {
                return false;
            };
            // Only the answer was wanted: no scope is pulled through.
            let _ = source.scope.cancel().await;
            true
        })
    });
    let on_record = civilization.providers.identities();
    let mut listed = Vec::with_capacity(on_record.len());
    let mut unlisted = Vec::new();
    let mut lacked = None;
    let mut reason = None;
    for identity in on_record.iter().cloned() {
        if !civilization.live.is_provider_connected(&identity).await {
            continue;
        }
        match judge(civilization, &identity, needs).await {
            Judged::Fit => listed.push(identity),
            Judged::Lacks(what) => lacked = Some(what),
            Judged::Unlisted(why) => {
                reason = Some(why);
                unlisted.push(identity);
            }
        }
    }
    let candidates = if !listed.is_empty() {
        listed
    } else if !unlisted.is_empty() && held(asked).await {
        unlisted
    } else {
        Vec::new()
    };
    if candidates.is_empty() {
        return Err(match (reason, lacked) {
            (Some(reason), _) => NoProvider::NoSource(no_source(&reason, needs)),
            (None, Some(what)) => NoProvider::NoneCapable(what),
            (None, None) => NoProvider::None,
        });
    }
    let mut keyed: Vec<_> = candidates
        .into_iter()
        .map(|identity| {
            let key = match civilization.live.capacity(&identity) {
                Some(capacity) => (false, Reverse(capable::headroom(&capacity, needs))),
                None => (true, Reverse(0)),
            };
            (key, identity)
        })
        .collect();
    // Stable: the record's order stands among equals.
    keyed.sort_by_key(|(key, _)| *key);
    Ok(keyed.into_iter().map(|(_, identity)| identity).collect())
}

/// What one connected provider's judgement came to.
enum Judged {
    /// It holds out everything the run needs and lists a registry
    /// the image's references name — or the run names no image.
    Fit,
    /// Its capabilities lack something the run needs: what.
    Lacks(String),
    /// It holds out everything the run needs, and lists no registry
    /// the image's references name: why, as [`capable::registry`]
    /// says it. Whether a store holds the image decides it.
    Unlisted(String),
}

/// One provider judged, capabilities first — whether it runs
/// containers at all, see [`capable::check`]
/// — and the registry second, from its cached info; a provider whose info the civilization has not
/// cached — not connected, read between two looks — is judged fit
/// and refused by the run instead.
async fn judge(civilization: &Civilization, identity: &Identity, needs: &Needs) -> Judged {
    let Some(info) = civilization.live.capabilities(identity).await else {
        return Judged::Fit;
    };
    if let Err(what) = capable::check(&info) {
        return Judged::Lacks(what);
    }
    if let Some(image) = &needs.image {
        if let Err(why) = capable::registry(&info, image) {
            return Judged::Unlisted(why);
        }
    }
    Judged::Fit
}

/// Whether some connected provider or remote civilization can supply the
/// image: the ask spawned at the chooser's start, waited for here
/// and nowhere else. No ask — the run names no image — and an ask
/// whose task ended without answering are both no.
async fn held(asked: Option<JoinHandle<bool>>) -> bool {
    match asked {
        Some(task) => task.await.unwrap_or(false),
        None => false,
    }
}

/// Why the image cannot be sourced: the registry test's reason, and
/// that no store holds it.
fn no_source(reason: &str, needs: &Needs) -> String {
    let digest = needs.image.as_ref().map(|image| image.digest.as_str()).unwrap_or_default();
    format!("{reason}, and no connected provider or remote civilization holds the image {digest}")
}
