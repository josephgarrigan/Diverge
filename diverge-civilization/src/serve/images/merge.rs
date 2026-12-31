//! Merging images into one, in the civilization's Store on a provider.

use std::sync::Arc;

use diverge_sdk::civilization::endpoints::images::merge::client::request;
use diverge_sdk::civilization::endpoints::images::merge::server::response::{Frame, Merged};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::future::join_all;
use tokio::sync::mpsc;

use super::bring::{self, Failure, Step};
use super::join::{self, Stopped, Taken};
use crate::civilization::Civilization;
use crate::serve::reply;
use crate::store;
use crate::images;

/// Answer the merge — what happened as it happened, then how it
/// ended — and finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) {
    let answer = match serve(&scope, frame, civilization).await {
        Ok(answer) => answer,
        Err(error) => Frame::Error(reply::failure(&error)),
    };
    reply::reply(&scope, &answer).await;
    scope.send_response_finish().await;
}

/// The answer that ends the merge, everything that happened before it
/// sent on the scope as it happened. The rules:
///
/// 1. **The provider named**: `NotFound` for one the civilization keeps no
///    record of; `Error` for one not connected now;
///    `Unsupported` for one with no Store.
/// 2. **The platforms of each image**, by [`join::taken`], every
///    image at once: those it names, or every platform its manifest
///    names. `Unavailable` for a digest whose manifest no source
///    supplies.
/// 3. `PlatformRepeated` for a platform two images take.
/// 4. **Brought in and merged**, by [`join::join`]: each blob pulled
///    told as `Blob`, each set of platforms that landed as `Added`,
///    and its end the answer — `Merged`, or why not.
async fn serve(scope: &ScopeHandle, frame: request::Frame, civilization: &Arc<Civilization>) -> Result<Frame, store::Error> {
    // Rule 1.
    if civilization.providers.record(&frame.provider).is_none() {
        return Ok(Frame::NotFound);
    }
    let Some(info) = civilization.live.capabilities(&frame.provider).await else {
        return Ok(Frame::Error(reply::failure(&"the provider is not connected now")));
    };
    if !info.capabilities.images.store {
        return Ok(Frame::Unsupported);
    }
    // Rule 2.
    let held = join::stores(civilization).await;
    let alone = frame.images.len() == 1;
    let resolved = join_all(frame.images.iter().map(|part| join::taken(civilization, &held, &part.digest, part.platforms.as_ref(), alone))).await;
    let Some(parts) = resolved.into_iter().collect::<Option<Vec<Taken>>>() else {
        return Ok(Frame::Unavailable);
    };
    // Rule 3.
    if join::repeated(&parts) {
        return Ok(Frame::PlatformRepeated);
    }
    let handle = match images::handle(civilization, &frame.provider).await {
        Ok(handle) => handle,
        Err(fail) => return Ok(Frame::Error(fail.error())),
    };
    // Rule 4.
    let (steps, said) = mpsc::unbounded_channel();
    // The client's cancel, or its connection gone, is the word: see
    // [`bring::Stop`].
    let (word, stop) = bring::stop();
    let (joined, ()) = tokio::select! {
        ended = async { tokio::join!(join::join(civilization, &frame.provider, &handle, &held, &parts, steps, &stop), tell(scope, said)) } => ended,
        never = bring::watch(scope, word) => match never {},
    };
    Ok(match joined {
        Ok(joined) => Frame::Merged(Merged {
            digest: joined.digest,
            created: joined.created,
            bytes: joined.merged.flatten(),
        }),
        Err(Stopped::Brought(failure)) => refusal(failure),
        Err(Stopped::PlatformRepeated) => Frame::PlatformRepeated,
        Err(Stopped::InsufficientCapacity) => Frame::InsufficientCapacity,
        Err(Stopped::Unsupported) => Frame::Unsupported,
        Err(Stopped::Error(error)) => Frame::Error(error),
    })
}

/// Every step told while the images are brought in, sent on the
/// client's scope as the merge's own frame, in the order told, until
/// nobody is left to tell one.
async fn tell(scope: &ScopeHandle, mut said: mpsc::UnboundedReceiver<Step>) {
    while let Some(step) = said.recv().await {
        let frame = match step {
            Step::Blob(blob) => Frame::Blob(blob),
            Step::Added(added) => Frame::Added(added),
        };
        reply::reply(scope, &frame).await;
    }
}

/// A failure to bring an image in, as the answer of the same name.
fn refusal(failure: Failure) -> Frame {
    match failure {
        Failure::Unavailable => Frame::Unavailable,
        Failure::InsufficientCapacity => Frame::InsufficientCapacity,
        Failure::ProofFailed => Frame::ProofFailed,
        Failure::Malformed => Frame::Malformed,
        Failure::Unsupported => Frame::Unsupported,
        Failure::PlatformNotFound => Frame::PlatformNotFound,
        Failure::Error(error) => Frame::Error(error),
    }
}
