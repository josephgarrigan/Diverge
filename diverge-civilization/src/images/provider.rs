//! A provider to ask about its images.

use diverge_sdk::civilization::agent_log::Identity;

use super::Error;
use crate::civilization::Civilization;
use crate::pool::Picked;

/// A connection to the provider, which must be connected now, picked
/// for the one operation that asks: what every operation on an image
/// rides, taken immediately before it is asked and kept for its whole
/// length — see [`Picked`].
pub async fn handle(civilization: &Civilization, identity: &Identity) -> Result<Picked, Error> {
    civilization
        .live
        .provider(identity)
        .await
        .map_err(|down| Error(format!("the provider is not connected now: {down}")))
}
