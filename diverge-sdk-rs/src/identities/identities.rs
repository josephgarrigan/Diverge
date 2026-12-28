//! The identities, open.

use std::path::Path;
use std::sync::Arc;

use super::{Error, Files, Name, Storage};

/// Identities, open: where they are kept, and the HTTP client every
/// login and refresh speaks to an issuer with. Cloning it shares both.
#[derive(Debug, Clone)]
pub struct Identities {
    pub(super) storage: Arc<dyn Storage>,
    pub(super) http: reqwest::Client,
}

impl Identities {
    /// The identities under `<root>/identities/`, as [`Files`] keeps
    /// them.
    pub async fn open(root: &Path) -> Result<Identities, Error> {
        Identities::with(Arc::new(Files::open(root).await?))
    }

    /// The identities `storage` keeps. The HTTP client follows no
    /// redirect, so no issuer's answer can send a request elsewhere.
    pub fn with(storage: Arc<dyn Storage>) -> Result<Identities, Error> {
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(Error::Http)?;
        Ok(Identities { storage, http })
    }

    /// Every identity, by issuer and then subject. No token is read.
    pub async fn list(&self) -> Result<Vec<Name>, Error> {
        self.storage.list().await
    }

    /// Remove `name`, and its key with it: whether there was one. The
    /// issuer is not told: its refresh token simply goes unused.
    pub async fn remove(&self, name: &Name) -> Result<bool, Error> {
        self.storage.remove(name).await
    }
}
