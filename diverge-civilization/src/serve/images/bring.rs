//! Bringing platforms of an image onto a provider: what a push and a
//! publish both do.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::images::push::server::response::{Added, Blob};
use diverge_sdk::provider::client::{Manifest, OciStore};
use diverge_sdk::provider::endpoints::images::push::client::execute::serve as supply;
use diverge_sdk::provider::endpoints::images::push::client::request::Frame as Ask;
use diverge_sdk::provider::endpoints::images::push::server::response::{Frame as Said, Pushed};
use diverge_sdk::shared::containers::oci;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::containers::response::Source as Came;
use diverge_sdk::shared::error::Error;
use diverge_sdk::wire::client::handle::Handle;
use diverge_sdk::wire::credit::Receiver;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::encode::{Encode as _, Writer};
use diverge_sdk::wire::frame::server::ServerFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use tokio::sync::{mpsc, watch};
use tokio::task::{JoinHandle, JoinSet};

use crate::containers::images;
use crate::civilization::Civilization;
use crate::serve::reply;

/// Something that happened while platforms were brought in, told as
/// it happened: what a push and a publish each send on as their own
/// frame.
pub enum Step {
    /// A blob the provider pulled from its caller, and verified.
    Blob(Blob),
    /// Platforms that are now held on the provider.
    Added(Added),
}

/// Where a [`Step`] is told.
pub type Steps = mpsc::UnboundedSender<Step>;

/// The word that the request the work is for is over: its client
/// cancelled it, or left. `true` once it is. The rules:
///
/// 1. Work that brings platforms in runs on tasks of its own, and
///    holds sources it must let go of in its own time, so it is told
///    to stop and is never dropped.
/// 2. Told, a search ends and lets its sources go; a push to the
///    provider is let go, which cancels it there, and releases its
///    source; nothing further is begun.
/// 3. What was added before the word stays.
pub type Stop = watch::Receiver<bool>;

/// A [`Stop`] and what says it.
pub fn stop() -> (watch::Sender<bool>, Stop) {
    watch::channel(false)
}

/// Say the word once `scope` is over, and never return: what a handler
/// runs beside the work it gave the [`Stop`] to, the work being what
/// ends the two.
pub async fn watch(scope: &ScopeHandle, word: watch::Sender<bool>) -> std::convert::Infallible {
    scope.over().await;
    word.send_replace(true);
    std::future::pending().await
}

/// Resolves once the word is said. The sayer gone is the handler gone,
/// which is the same end.
pub async fn stopped(stop: &Stop) {
    let mut stop = stop.clone();
    let _ = stop.wait_for(|over| *over).await;
}

/// Why platforms were not brought in: the provider's refusals of a
/// push, and a failure.
pub enum Failure {
    /// A platform has no source, or a source did not supply all of it.
    Unavailable,
    /// The Store has no room.
    InsufficientCapacity,
    /// A source supplied the image and did not prove it holds it.
    ProofFailed,
    /// The image is not one the provider takes.
    Malformed,
    /// The provider has no Store.
    Unsupported,
    /// A platform named is not one the image has.
    PlatformNotFound,
    /// A failure, in the civilization's words or the provider's.
    Error(Error),
}

/// How one push to the provider ended.
pub enum Ended {
    /// The platforms named are in the Store: the provider's word.
    Pushed(Pushed),
    /// The civilization held every platform named there already: the digest.
    Exists(String),
    /// Nothing of it was added.
    Failed(Failure),
}

/// How [`bring`] ended.
pub enum Brought {
    /// Every platform is held, and at least one push moved something:
    /// the image's size as the provider counts it once the last is
    /// counted, and where the last to end took its platforms from.
    Pushed { bytes: u64, source: Came },
    /// Every platform was held already.
    Exists,
    /// A platform is not held: the first failure to end. What the
    /// other pushes added stays, and was told.
    Failed(Failure),
}

/// The platforms `platforms` of `image` brought into the civilization's
/// Store on the provider `handle` reaches, from wherever the civilization
/// finds them. The rules:
///
/// 1. **Searched as a read is.** Every provider connected, the one
///    pushed to among them, and every remote civilization recorded is asked
///    at once which platforms of the image it can supply, as
///    [`images::search`] asks. The provider pushed to answers with
///    what the civilization owns there already, or, where it owns
///    nothing of the image there, with what its registries serve.
/// 2. **Nothing moves until every platform is found.** The search is
///    waited for to its end. The platforms named that no source
///    supplies are put to the provider first, as one push with nobody
///    to ask: a provider holding some platforms of an image offers
///    those alone, and its push still takes the others from its
///    registries. That push adds all of them or none, and its failure
///    is the end: every source found is let go, and nothing else is
///    asked of the provider.
/// 3. **One push for each source.** Each source's platforms are one
///    push to the provider, naming those and no other, answered
///    through that source alone: see [`from_source`]. They run at
///    once, and none waits for another.
/// 4. **Told as it happens.** Each blob a push pulls is a
///    [`Step::Blob`]. Each push that ends with its platforms held is
///    one [`Step::Added`], told as it ends: with the bytes and where
///    the provider took them from, or, where the provider held them
///    all already, with no bytes and `store`.
/// 5. **The end.** Every push is waited for, whatever another ended
///    as: see [`Brought`].
///
/// 6. **Stopped.** The request over ([`Stop`]) ends the search and lets
///    every source go; pushes under way are each let go, and waited
///    for as rule 5 has it.
pub async fn bring(civilization: &Arc<Civilization>, handle: &Handle, image: &Image, platforms: &[String], steps: &Steps, stop: &Stop) -> Brought {
    // Rule 1.
    let reach = images::Reach { except: None };
    let mut search = images::search(civilization, image, reach, &[], images::Wanted::Every(platforms.to_vec()));
    let mut sources: Vec<(Arc<images::Source>, Vec<String>)> = Vec::new();
    let mut over = false;
    loop {
        let found = tokio::select! {
            found = search.next() => found,
            // Rule 6.
            () = stopped(stop) => {
                over = true;
                break;
            }
        };
        let Some(found) = found else {
            break;
        };
        match sources.iter_mut().find(|(source, _)| Arc::ptr_eq(source, &found.source)) {
            Some((_, platforms)) => platforms.extend(found.platforms),
            None => sources.push((found.source, found.platforms)),
        }
    }
    search.stop().await;
    if over {
        for (source, _) in sources {
            images::let_go(source);
        }
        return Brought::Failed(Failure::Error(reply::failure(&"the request was cancelled")));
    }
    // Rule 2.
    let mut pushed: Option<(u64, Came)> = None;
    let missing: Vec<String> = platforms.iter().filter(|platform| !sources.iter().any(|(_, found)| found.contains(platform))).cloned().collect();
    if !missing.is_empty() {
        let ask = Ask {
            image: image.clone(),
            platforms: missing.clone(),
        };
        let ended = from_source(handle.clone(), ask, None, steps.clone(), stop.clone()).await;
        if let Some(failure) = told(ended, missing, steps, &mut pushed) {
            for (source, _) in sources {
                images::let_go(source);
            }
            return Brought::Failed(failure);
        }
    }
    // Rule 3.
    let mut pushes = JoinSet::new();
    for (source, platforms) in sources {
        let ask = Ask {
            image: image.clone(),
            platforms: platforms.clone(),
        };
        let (handle, steps, stop) = (handle.clone(), steps.clone(), stop.clone());
        pushes.spawn(async move { (platforms, from_source(handle, ask, Some(source), steps, stop).await) });
    }
    // Rules 4 and 5.
    let mut failed: Option<Failure> = None;
    while let Some(joined) = pushes.join_next().await {
        let (platforms, ended) = match joined {
            Ok(ended) => ended,
            Err(error) => {
                failed.get_or_insert(Failure::Error(reply::failure(&error)));
                continue;
            }
        };
        if let Some(failure) = told(ended, platforms, steps, &mut pushed) {
            failed.get_or_insert(failure);
        }
    }
    match (failed, pushed) {
        (Some(failure), _) => Brought::Failed(failure),
        (None, Some((bytes, source))) => Brought::Pushed { bytes, source },
        (None, None) => Brought::Exists,
    }
}

/// How the push of `platforms` ended, told on `steps` as rule 4 of
/// [`bring`] has it and counted in `pushed`; its failure, where it
/// failed.
fn told(ended: Ended, platforms: Vec<String>, steps: &Steps, pushed: &mut Option<(u64, Came)>) -> Option<Failure> {
    let (bytes, source) = match ended {
        Ended::Pushed(said) => (Some(said.bytes), said.source),
        Ended::Exists(_) => (None, Came::Store),
        Ended::Failed(failure) => return Some(failure),
    };
    if let Some(bytes) = bytes {
        let most = pushed.as_ref().map_or(bytes, |(before, _)| bytes.max(*before));
        *pushed = Some((most, source.clone()));
    }
    let _ = steps.send(Step::Added(Added { platforms, bytes, source }));
    None
}

/// One push to the provider whose asks are answered from the one
/// `source` it is for: the provider's own push executor answers each
/// from that source's read scope, through [`Sourced`]. The source is
/// released when the push ends, however it ends. With no source every
/// ask is answered with nothing, and the push has what the provider's
/// own registries serve.
async fn from_source(handle: Handle, ask: Ask, source: Option<Arc<images::Source>>, steps: Steps, stop: Stop) -> Ended {
    let pulls = Arc::new(images::Pulls::new());
    if let Some(source) = source {
        pulls.keep(source).await;
    }
    let ended = put(&handle, ask, &steps, &stop, |asks, remote, image| {
        let sourced = Arc::new(Sourced { pulls: Arc::clone(&pulls) });
        tokio::spawn(supply(asks, handle.clone(), remote, Arc::new(image), sourced))
    })
    .await;
    pulls.release().await;
    ended
}

/// One push to the provider, asked as the civilization itself, so that what
/// it brings in goes into the civilization's Store there. The rules:
///
/// 1. **The provider's asks are `answer`'s.** Once the push is open,
///    `answer` is handed the stream of channels the provider opens on
///    it, the push's scope and its image, and starts the task that
///    answers them: from a source, or by carrying each to a client.
/// 2. **The provider's answers.** Each blob pulled is a
///    [`Step::Blob`], told as it comes. Its `Pushed` and its `Exists`
///    end the push well; its six refusals are the [`Failure`] of the
///    same name; its error is the failure, in its words; a push that
///    would not open, an exchange that broke, or one that ended with
///    no result, is the failure, in the civilization's.
/// 3. **The answering ends with the push**: whatever answer is still
///    on its way then is let go.
/// 4. **Stopped.** The request over ([`Stop`]) ends the push as a
///    failure, in the civilization's words: its scope on the provider is let
///    go, which sends the push's cancel, and the provider stops
///    pulling and keeps nothing of a platform it had not finished.
pub async fn put<F>(handle: &Handle, ask: Ask, steps: &Steps, stop: &Stop, answer: F) -> Ended
where
    F: FnOnce(Receiver, u32, Image) -> JoinHandle<()>,
{
    let failed = |error: &dyn std::fmt::Display| Ended::Failed(Failure::Error(reply::failure(&error.to_string())));
    let mut payload = Vec::new();
    if let Err(error) = ask.encode(&mut Writer::new(&mut payload)) {
        return failed(&error);
    }
    let mut remote = match handle.send_request(&payload).await {
        Ok(remote) => remote,
        Err(error) => return failed(&error),
    };
    // Rule 1.
    let answering = answer(remote.request_receiver, remote.scope, ask.image);
    // Rule 2.
    let ended = loop {
        let received = tokio::select! {
            received = remote.response_receiver.recv() => received,
            // Rule 4.
            () = stopped(stop) => break failed(&"the request was cancelled"),
        };
        let Some(bytes) = received else {
            break failed(&"the connection to the provider ended with the push open");
        };
        let payload = match ServerFrame::decode(&bytes) {
            Ok(ServerFrame::Response { payload, .. }) => payload,
            Ok(ServerFrame::ResponseFinish { .. }) => break failed(&"the provider ended the push with no result"),
            Ok(_) => continue,
            Err(error) => break failed(&error),
        };
        match Said::decode(payload) {
            Ok(Said::Blob(blob)) => {
                let _ = steps.send(Step::Blob(Blob {
                    digest: blob.digest,
                    bytes: blob.bytes,
                }));
            }
            Ok(Said::Pushed(pushed)) => break Ended::Pushed(pushed),
            Ok(Said::Exists(exists)) => break Ended::Exists(exists.digest),
            Ok(Said::InsufficientCapacity) => break Ended::Failed(Failure::InsufficientCapacity),
            Ok(Said::Unavailable) => break Ended::Failed(Failure::Unavailable),
            Ok(Said::ProofFailed) => break Ended::Failed(Failure::ProofFailed),
            Ok(Said::Malformed) => break Ended::Failed(Failure::Malformed),
            Ok(Said::Unsupported) => break Ended::Failed(Failure::Unsupported),
            Ok(Said::PlatformNotFound) => break Ended::Failed(Failure::PlatformNotFound),
            Ok(Said::Error(error)) => break Ended::Failed(Failure::Error(error)),
            Err(error) => break failed(&error),
        }
    };
    // Rule 3.
    answering.abort();
    ended
}

/// A provider's asks on one push answered by the civilization, from the one
/// source the push is for, kept in `pulls`: read through it as a
/// run's asks are — see [`images`](crate::containers::images).
struct Sourced {
    /// The one scope held on the source.
    pulls: Arc<images::Pulls>,
}

impl OciStore for Sourced {
    async fn holds(&self, image: &Image) -> Option<String> {
        self.pulls.held().await.map(|_| images::name(&image.digest))
    }

    type Blob = images::Blob;

    async fn manifest(&self, _image: &Image, digest: &str) -> Option<Manifest> {
        images::manifest(&self.pulls, digest).await
    }

    async fn blob(&self, _image: &Image, digest: &str) -> Option<Self::Blob> {
        images::blob(&self.pulls, digest).await
    }

    async fn prove(&self, _image: &Image, request: &oci::prove::request::Request) -> Option<[u8; 32]> {
        images::prove(&self.pulls, request).await
    }
}
