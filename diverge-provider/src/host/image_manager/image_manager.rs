//! The manager over the Store.

use diverge_sdk::shared::Identity;
use std::sync::Arc;

use futures_util::{future, stream};

use super::{Error, Publish, Push, Served, Store, merge, publish, push, resolve};
use crate::host::container_deployer::ContainerDeployer;
use crate::host::image_registry::Digest;
use crate::host::registry_client::RegistryClient;
use crate::host::tools::podman;
use crate::protocol::image_manager;
use crate::protocol::image_source::ImageSource;
use crate::protocol::oci_store;
use crate::protocol::progress::{Merging, Publishing, Pushing};
use diverge_sdk::provider::endpoints::images::delete::server::response::Deletion;
use diverge_sdk::provider::endpoints::images::list::server::response::Image;
use diverge_sdk::provider::endpoints::images::merge::client::request::Part;
use diverge_sdk::provider::endpoints::images::publish::client::request::Credential;
use diverge_sdk::shared::containers::request::Image as Wanted;
use diverge_sdk::shared::containers::request::Reference;

/// This provider's image manager: the Store, the blob store an image
/// a registry serves is brought through, the deployer a delete reaches the cache
/// through, and the registry client a push and a pull fetch with.
///
/// It is the provider's [`OciStore`](oci_store::OciStore) as well as
/// its [`ImageManager`](image_manager::ImageManager): a pull opens
/// from one resolution — see [`resolve`] — so an image is held
/// exactly where the scope serves it and proves it.
#[derive(Debug)]
pub struct ImageManager {
    /// The Store; `None` where the configuration has none.
    store: Option<Arc<Store>>,
    /// The blob store: the Store, or — with none — the deployer's own
    /// with no room, which an image a registry serves is brought
    /// through for a pull.
    blobs: Arc<Store>,
    /// The deployer: its cache, for a delete's in-use answer.
    /// `None` where the provider uses no podman, which is a provider
    /// with no Store: nothing here that needs it is reached.
    deployer: Option<Arc<ContainerDeployer>>,
    /// The client of the registries the configuration lists.
    registries: Arc<RegistryClient>,
}

impl ImageManager {
    /// A manager over `store` and the blob store `blobs`, with the
    /// deployer and the registry client.
    pub fn new(
        store: Option<Arc<Store>>,
        blobs: Arc<Store>,
        deployer: Option<Arc<ContainerDeployer>>,
        registries: Arc<RegistryClient>,
    ) -> Self {
        ImageManager {
            store,
            blobs,
            deployer,
            registries,
        }
    }
}

impl image_manager::ImageManager for ImageManager {
    type Error = Error;

    /// The identity's ownership records; none with no Store.
    async fn list(&self, client_identity: &Identity) -> Result<Vec<Image>, Error> {
        match &self.store {
            Some(store) => store.list(client_identity).await,
            None => Ok(Vec::new()),
        }
    }

    type Push = Push;

    /// The push, on a task of its own; with no Store, the one error.
    async fn push(&self, client_identity: &Identity, image: &Wanted, platforms: &[String], source: ImageSource) -> Self::Push {
        match &self.store {
            Some(store) => push(Arc::clone(store), Arc::clone(&self.registries), client_identity, image, platforms, source),
            None => Box::pin(stream::once(future::ready(Err::<Pushing, Error>(Error::Absent)))),
        }
    }

    /// The merge; with no Store, the one error.
    async fn merge(&self, client_identity: &Identity, parts: &[Part]) -> Result<Merging, Error> {
        match &self.store {
            Some(store) => merge(store, client_identity, parts).await,
            None => Err(Error::Absent),
        }
    }

    type Publish = Publish;

    /// The publish, on a task of its own; with no Store, the one
    /// error.
    async fn publish(&self, client_identity: &Identity, digest: &str, reference: &Reference, tags: &[String], credential: Option<&Credential>) -> Self::Publish {
        match &self.store {
            Some(store) => publish(Arc::clone(store), Arc::clone(&self.registries), client_identity, digest, reference, tags, credential),
            None => Box::pin(stream::once(future::ready(Err::<Publishing, Error>(Error::Absent)))),
        }
    }

    /// The ownership removed, or the platforms named taken out of it,
    /// and the Store pruned of what nothing else reaches. `None` for
    /// a digest the identity owns no image by. The rules:
    ///
    /// 1. **All of them, or none.** A platform named that the
    ///    identity's record of the image does not hold is
    ///    `PlatformNotHeld`, before anything is changed.
    /// 2. **The whole image** where no platform is named, and where
    ///    every platform the record holds is: an image held for no
    ///    platform is no image.
    /// 3. **In use** where a container runs the image's copy in the
    ///    cache and what goes includes what it runs: the whole image,
    ///    or a platform this provider runs — see
    ///    [`host`](super::manifest::host). A platform the provider does not run is
    ///    no container's, and goes.
    /// 4. **The whole image:** the ownership removed and the Store
    ///    pruned. The cache's copy, when one is held under the
    ///    provider's own registry's names alone and nobody else holds
    ///    the digest, is removed too.
    /// 5. **Some platforms:** the record's platforms narrowed, read
    ///    and written in one step under the records' lock so that a
    ///    push widening the same record at the same moment is not
    ///    undone; its bytes counted again; and the Store pruned, which
    ///    keeps every blob another platform, another image, another
    ///    owner or the cache still reaches. The cache's copy stays.
    async fn delete(&self, client_identity: &Identity, digest: &str, platforms: &[String]) -> Result<Option<Deletion>, Error> {
        let (Some(store), Some(deployer), Some(parsed)) = (&self.store, &self.deployer, Digest::parse(digest)) else {
            return Ok(None);
        };
        let Some(owned) = store.owned(client_identity, &parsed).await? else {
            return Ok(None);
        };
        // Rule 1.
        if platforms.iter().any(|platform| !owned.platforms.contains(platform)) {
            return Ok(Some(Deletion::PlatformNotHeld));
        }
        // Rule 2.
        let whole = platforms.is_empty() || owned.platforms.iter().all(|platform| platforms.contains(platform));
        // Rule 3.
        let host = super::manifest::host();
        let runs = |platform: &String| platform == &host || platform.strip_prefix(host.as_str()).is_some_and(|variant| variant.starts_with('/'));
        let copy = podman::image_by_digest_any(digest).await.ok().flatten();
        if let Some((id, _)) = &copy {
            if (whole || platforms.iter().any(runs)) && deployer.running_image(id).await {
                return Ok(Some(Deletion::InUse));
            }
        }
        if !whole {
            // Rule 5.
            let narrowed = store.amend(client_identity, &parsed, |record| record.platforms.retain(|platform| !platforms.contains(platform))).await?;
            let Some(narrowed) = narrowed else {
                return Ok(None);
            };
            let bytes = store.image_bytes(&parsed, &narrowed.platforms).await;
            store.amend(client_identity, &parsed, |record| record.bytes = bytes).await?;
            store.prune().await?;
            return Ok(Some(Deletion::Deleted));
        }
        // Rule 4.
        if !store.disown(client_identity, &parsed).await? {
            return Ok(None);
        }
        if let Some((id, own)) = copy {
            if !own && !store.owned_by_anyone(&parsed).await? {
                let removed = podman::podman(["rmi", &id]).await.is_ok_and(|finished| finished.status.success());
                if removed {
                    deployer.forget_image(&id).await;
                }
            }
        }
        Ok(Some(Deletion::Deleted))
    }
}

impl oci_store::OciStore for ImageManager {
    type Error = Error;

    type Served = Served;

    /// The image as [`resolve`] finds it for the caller, opened for
    /// one scope — see [`Served`]. A resolution that fails to answer
    /// is the error; one that finds nothing, or a registry's manifest
    /// that could not be written to the blob store, serves nothing.
    async fn open(&self, client_identity: &Identity, image: &Wanted) -> Result<Option<Served>, Error> {
        let Some(resolved) = resolve(self.store.as_deref(), &self.registries, client_identity, image).await? else {
            return Ok(None);
        };
        Ok(Served::open(resolved, self.store.as_ref(), &self.blobs, &self.registries, client_identity).await)
    }
}
