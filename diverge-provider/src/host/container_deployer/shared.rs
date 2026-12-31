//! What a deployer and every container it started hold between them.

use super::Images;
use crate::host::Limit;
use tokio::sync::RwLock;

/// The caps and the image cache: taken from by a deploy, given back
/// to by a container's stop, so both hold it.
#[derive(Debug)]
pub struct Shared {
    /// `container_overlay_disk` against the running containers'
    /// `disk`.
    pub disk: Limit,
    /// `memory` against the running containers' `memory`.
    pub memory: Limit,
    /// The image cache.
    pub images: Images,
    /// Whether containers may still be made. Read, and held, for as
    /// long as one is being made; written once, by the sweep of a
    /// provider that stops, which so waits for every container in the
    /// making and is followed by none.
    pub open: RwLock<bool>,
}
