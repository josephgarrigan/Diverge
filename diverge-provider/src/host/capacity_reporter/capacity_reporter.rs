//! The reporter.

use diverge_sdk::shared::Identity;
use std::sync::Arc;

use diverge_sdk::provider::endpoints::capacity::server::response::Frame;

use super::Error;
use crate::host::container_deployer::ContainerDeployer;
use crate::host::image_manager::Store;
use crate::protocol::capacity_reporter;

/// The host's capacity reporter: the Store's room and the deployer's
/// two caps, each as of now.
#[derive(Debug)]
pub struct CapacityReporter {
    /// The Store; `None` where the configuration has
    /// none, and then its room is `0`.
    store: Option<Arc<Store>>,
    /// The deployer, whose caps hold the memory and the overlay room;
    /// `None` where the provider uses no podman, and then each is `0`.
    deployer: Option<Arc<ContainerDeployer>>,
}

impl CapacityReporter {
    /// A reporter over the Store and the deployer, each where there is
    /// one.
    pub fn new(store: Option<Arc<Store>>, deployer: Option<Arc<ContainerDeployer>>) -> Self {
        CapacityReporter { store, deployer }
    }
}

impl capacity_reporter::CapacityReporter for CapacityReporter {
    type Error = Error;

    /// The three numbers: `images_disk` is the store's
    /// capacity less what its ownerships hold, or `0` with no Store;
    /// the container numbers are what remains of the two caps, each
    /// `0` on a provider that runs no containers. The
    /// identity narrows nothing: this host allots every caller the
    /// whole of the room.
    async fn capacity(&self, _: &Identity) -> Result<Frame, Error> {
        let images_disk = match &self.store {
            Some(store) => store.room().await.map_err(Error::Images)?,
            None => 0,
        };
        Ok(Frame {
            images_disk,
            container_memory: self.deployer.as_ref().map_or(0, |deployer| deployer.memory_room()),
            container_disk: self.deployer.as_ref().map_or(0, |deployer| deployer.disk_room()),
        })
    }
}
