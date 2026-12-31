//! The container's `/civilization` connections.

use std::sync::Arc;

use diverge_sdk::provider::client::Civilization as CivilizationAnswerer;
use diverge_sdk::shared::containers::civilization as pair;
use tokio::sync::mpsc::Receiver;

use super::Answerer;
use crate::judge::{Running, Who};
use crate::serve::{self, PairFrames};

/// A connection the container's program opened, an agent's or a
/// tool's alike: served as the container it is, by
/// [`serve::serve_pair`], the same session and dispatch a socket gets,
/// no token passing. What it may do is its template's authorizer's to
/// say, asked of every request as an account's is. Every frame the program sends
/// is a use of the container, and every scope it has open holds the
/// container up for the scope's life: rule 7 of
/// [`idle_tool`](crate::containers::idle_tool), and the same hold of an
/// agent's clock.
impl CivilizationAnswerer for Answerer {
    type Frames = PairFrames;

    async fn connect(&self, _: u32, from_program: Receiver<pair::client::Owned>) -> Option<Self::Frames> {
        let who = Who::Container(Running { stamp: self.stamp.clone(), container: self.container });
        Some(serve::serve_pair(Arc::clone(&self.civilization), who, from_program, Some(serve::Held { scopes: Arc::clone(&self.scopes), touched: self.touched.clone() })))
    }
}
