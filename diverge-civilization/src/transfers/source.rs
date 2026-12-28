//! Where a transfer or a download reads from.

use super::Fail;
use crate::containers::{Opened, files};
use crate::content::{Found, Pieces};

/// What is read: a container, opened for the operation.
#[derive(Clone)]
pub struct Source(pub Opened);

impl Source {
    /// What is at `path` in the source.
    pub async fn entry_at(&self, path: &[String]) -> Result<Found, Fail> {
        files::entry_at(&self.0, path).await.map_err(Fail::Error)
    }

    /// The file at `path` in the source, in pieces.
    pub async fn read(&self, path: &[String]) -> Result<Pieces, Fail> {
        self.0.touch();
        self.0.read(path.to_vec()).await.map_err(Fail::Error)
    }
}
