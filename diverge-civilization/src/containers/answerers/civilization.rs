//! The container's `/civilization` connections, served under the grants its
//! program declared.

use std::sync::Arc;

use diverge_sdk::provider::client::Civilization as CivilizationAnswerer;
use diverge_sdk::shared::containers::civilization as pair;
use tokio::sync::mpsc::Receiver;

use super::Answerer;
use crate::judge::{Declared, Fixed, Who};
use diverge_sdk::civilization::grant::Converted;
use crate::serve::{self, PairFrames};

/// A connection the container's program opened, an agent's or a
/// tool's alike: served under the grants its program declared at its
/// registration, none if it declared none, with what its `attached`
/// reaches read fresh, by
/// [`serve::serve_pair`], the same session and dispatch a socket gets,
/// for that standing — no token passes. Every frame the program sends
/// is a use of the container, and every scope it has open holds the
/// container up for the scope's life: rule 7 of
/// [`idle_tool`](crate::containers::idle_tool), and the same hold of an
/// agent's clock. A connection opened before the run's registration
/// is answered is served once it is, and never where it was refused:
/// see [`Answerer::settled`]. What the program sends meanwhile waits
/// in its queue.
impl CivilizationAnswerer for Answerer {
    type Frames = PairFrames;

    async fn connect(&self, _: u32, from_program: Receiver<pair::client::Owned>) -> Option<Self::Frames> {
        if !self.settled().await {
            return None;
        }
        let permissions = self.permissions.lock().await.clone();
        let who = Who::Container(Declared {
            fixed: Arc::new(Fixed::new(self.stamp.clone(), Converted::from(permissions))),
            container: self.container,
        });
        Some(serve::serve_pair(Arc::clone(&self.civilization), who, from_program, Some(serve::Held { scopes: Arc::clone(&self.scopes), touched: self.touched.clone() })))
    }
}
