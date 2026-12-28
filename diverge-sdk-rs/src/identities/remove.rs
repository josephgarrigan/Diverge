//! An identity's files removed.

use std::io;

use super::{Error, Files, Name};

impl Files {
    /// Remove `name`'s file, and its key with it, under its lock. The
    /// answer is whether there was a file. The lock file stays, as
    /// every lock file does, and the issuer is not told: its refresh
    /// token simply goes unused.
    pub(super) async fn removed(&self, name: &Name) -> Result<bool, Error> {
        let paths = self.paths(name);
        let Some(held) = self.locked(&paths).await? else {
            return Ok(false);
        };
        let removed = match tokio::fs::remove_file(&paths.record).await {
            Ok(()) => true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(source) => return Err(Error::Io { path: paths.record, source }),
        };
        match tokio::fs::remove_file(&paths.key).await {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(source) => return Err(Error::Io { path: paths.key, source }),
        }
        drop(held);
        Ok(removed)
    }
}
