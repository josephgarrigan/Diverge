//! The identities kept as files under a root.

use std::io;
use std::path::{Path, PathBuf};

use futures_util::future::BoxFuture;

use super::name::Paths;
use super::{Credential, Error, Key, Name, Record, Storage, Turn, key, record};
use crate::file_lock;

/// The folder under the root the identities are kept in.
pub const FOLDER: &str = "identities";

/// A root's identities, one file each and its key beside it, which every
/// Diverge program on the host shares: see the [rules](super), 1 to 3.
/// An identity's turn and its login are the one `.lock`, so a login
/// keeps every reader of the identity waiting; and since a record and
/// its key are two files, nothing is read without it.
#[derive(Debug, Clone)]
pub struct Files {
    pub(super) folder: PathBuf,
}

impl Files {
    /// The files under `<root>/identities/`, the folder made owner-only
    /// where it is absent.
    pub async fn open(root: &Path) -> Result<Files, Error> {
        let folder = root.join(FOLDER);
        folder_owned(&folder).await?;
        Ok(Files { folder })
    }

    /// The identity's lock, waited for; `None`, and no lock file made,
    /// where even the issuer's folder is absent.
    pub(super) async fn locked(&self, paths: &Paths) -> Result<Option<file_lock::Held>, Error> {
        match tokio::fs::metadata(&paths.folder).await {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(Error::Io { path: paths.folder.clone(), source }),
        }
        file_lock::wait_exclusive(&paths.lock).await.map(Some).map_err(Error::Lock)
    }

    /// The key and then the record written, each whole, under the
    /// caller's lock. A key already there is this one, and is left.
    async fn write(&self, kept: &Record, key: &Key) -> Result<(), Error> {
        let paths = self.paths(&kept.name());
        if key::read(&paths).await?.is_none_or(|there| there.thumbprint() != key.thumbprint()) {
            key::write(&paths, key).await?;
        }
        record::write(&paths, kept).await
    }
}

impl Storage for Files {
    fn reads_whole(&self) -> bool {
        false
    }

    fn turn<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Turn>, Error>> {
        Box::pin(async move { Ok(self.locked(&self.paths(name)).await?.map(|held| Box::new(held) as Turn)) })
    }

    fn login<'a>(&'a self, name: &'a Name, wait: bool) -> BoxFuture<'a, Result<Option<Turn>, Error>> {
        Box::pin(async move {
            let paths = self.paths(name);
            folder_owned(&paths.folder).await?;
            let held = if wait {
                Some(file_lock::wait_exclusive(&paths.lock).await.map_err(Error::Lock)?)
            } else {
                file_lock::try_exclusive(&paths.lock).await.map_err(Error::Lock)?
            };
            Ok(held.map(|held| Box::new(held) as Turn))
        })
    }

    fn read<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Credential>, Error>> {
        Box::pin(async move {
            let paths = self.paths(name);
            let Some(record) = record::read(&paths).await? else {
                return Ok(None);
            };
            Ok(Some(Credential { record, key: key::read(&paths).await? }))
        })
    }

    fn key<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Key>, Error>> {
        Box::pin(async move { key::read(&self.paths(name)).await })
    }

    fn refreshed<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(self.write(record, key))
    }

    fn signed_in<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(self.write(record, key))
    }

    fn remove<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<bool, Error>> {
        Box::pin(self.removed(name))
    }

    fn list(&self) -> BoxFuture<'_, Result<Vec<Name>, Error>> {
        Box::pin(self.names())
    }
}

/// Make `folder`, and those above it, where absent: owner-only on
/// Unix.
async fn folder_owned(folder: &Path) -> Result<(), Error> {
    let mut builder = tokio::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(folder).await.map_err(|source| Error::Io { path: folder.to_path_buf(), source })
}
