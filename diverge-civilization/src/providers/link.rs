//! What the civilization keeps of one connection to a provider.

use std::sync::Arc;

use diverge_sdk::provider::endpoints::info::server::response::Frame as Info;

use super::Source;
use crate::pool::Carries;

/// What the civilization keeps of one connection to a provider, beside its
/// handle: how it was made, and what the provider answered on it.
#[derive(Debug)]
pub struct Link {
    /// How the connection was made, and the IP at its other end: what
    /// an edit of an incoming record's `ips` judges it by.
    pub source: Source,
    /// What the provider answered its info on this connection: its
    /// version, the civilization's own, and its capabilities.
    pub info: Arc<Info>,
}

/// Every connection of a provider is the one provider: each answers
/// the same info, and one that answers another is not used beside
/// them. What the civilization reads a provider's capabilities off is so
/// any one of its connections.
impl Carries for Link {
    fn agrees(&self, other: &Link) -> Result<(), String> {
        if self.info == other.info { Ok(()) } else { Err("the provider answered another info on this connection than on its others".to_string()) }
    }
}
