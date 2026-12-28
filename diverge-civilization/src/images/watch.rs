//! Keeping a provider's Store mirror, while the provider is connected.

use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::provider::endpoints::images::list::client::{execute, request};
use diverge_sdk::shared::Identity;
use futures_util::StreamExt as _;

use super::{Mirror, Whole, describe};
use crate::civilization::{Civilization, Kind};
use crate::pool::{PAUSE, Picked, Pool};
use crate::providers::Link;

/// Keep the civilization's Store on `provider` listed for as long as this
/// is run: what the provider's services run while it is connected,
/// one listing to a provider, a fresh mirror for each, and a listing
/// that ends opened again on a connection picked then.
pub async fn keep(civilization: &Arc<Civilization>, provider: &Identity, pool: &Arc<Pool<Link>>) {
    loop {
        let began = Instant::now();
        let mirror = civilization.live.mirror_store(provider.clone()).await;
        civilization.live.changed(Kind::Images);
        match pool.pick().await {
            Ok(picked) => watch(civilization, &mirror, picked).await,
            Err(down) => {
                mirror.failed(down.to_string());
                civilization.live.changed(Kind::Images);
            }
        }
        tokio::time::sleep(PAUSE.saturating_sub(began.elapsed())).await;
    }
}

/// Open the provider's `images::list` on the connection `picked` and
/// keep `mirror` from it until the listing ends: every frame applied,
/// and the word that images changed said after each that changed
/// something. A listing that could not open, or that ends in the
/// provider's error, marks the mirror failed; the stream ending — its
/// connection gone — ends this and marks the mirror failed as well,
/// so that whoever waits for the listing to be whole is answered and
/// nobody reads a listing nothing feeds any more. The connection is
/// let go once the listing is open on it.
async fn watch(civilization: &Arc<Civilization>, mirror: &Arc<Mirror>, picked: Picked) {
    let opened = execute::execute(&picked, &request::Frame).await;
    drop(picked);
    let (mut listing, _stop) = match opened {
        Ok(opened) => opened,
        Err(error) => {
            mirror.failed(error.to_string());
            civilization.live.changed(Kind::Images);
            return;
        }
    };
    while let Some(item) = listing.next().await {
        let changed = match item {
            Ok(frame) => mirror.apply(frame).await,
            Err(execute::ExecuteStreamError::Refused(error)) => {
                mirror.failed(describe(&error));
                true
            }
            Err(error) => {
                mirror.failed(error.to_string());
                true
            }
        };
        if changed {
            civilization.live.changed(Kind::Images);
        }
    }
    // The stream ended: nothing feeds the mirror from here.
    if !matches!(mirror.whole(), Whole::Failed(_)) {
        mirror.failed("the provider's listing ended".to_string());
        civilization.live.changed(Kind::Images);
    }
}
