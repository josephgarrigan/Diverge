//! An image brought into the Store from a supplier — the caller, or a
//! registry the provider uses — blob by blob, only what the Store
//! lacks.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};

use bytes::Bytes;
use futures_util::{Stream, StreamExt as _};

use super::manifest::{self, Descriptor, Parsed, select};
use super::{Attempt, Error, Store};
use crate::host::image_registry::Digest;
use crate::host::registry_client::RegistryClient;
use crate::protocol::image_source::ImageSource;
use diverge_sdk::MAX_VALUE_SIZE;
use diverge_sdk::shared::containers::oci;

/// A blob's pieces, as a supplier hands them.
pub type Supplied = Pin<Box<dyn Stream<Item = Bytes> + Send>>;

/// Where an image's bytes are fetched from.
///
/// [`None`] is a digest the supplier does not supply; [`Err`] is a
/// supplier that could not be asked, in its own words.
pub trait Supplier: Send + Sync {
    /// The manifest under `digest`, whole.
    fn manifest(&self, digest: &Digest) -> impl Future<Output = Result<Option<Bytes>, String>> + Send;
    /// The blob under `digest`, piece by piece.
    fn blob(&self, digest: &Digest) -> impl Future<Output = Result<Option<Supplied>, String>> + Send;
}

/// Why an image could not be brought in.
#[derive(Debug)]
pub enum Fetch {
    /// The supplier does not supply a part of it.
    Unavailable,
    /// A manifest that is not one the provider takes, an index with no
    /// manifest for this provider's platform, or a blob of another
    /// size than its descriptor declares.
    Malformed,
    /// Bytes the supplier sent that are not their digest's.
    Corrupt,
    /// The supplier could not be asked.
    Supplier(String),
    /// The Store could not be read or written.
    Store(Error),
    /// A platform asked for is not one the image has.
    PlatformNotFound,
}

impl From<Error> for Fetch {
    fn from(error: Error) -> Self {
        Fetch::Store(error)
    }
}

/// An image's shape, its manifests in the Store: the digest it is
/// named by, the platform manifest when that is an index, and the
/// blobs its image manifest references — the config first, then every
/// layer in order, duplicates included — which is `D` past the
/// manifests.
#[derive(Debug, Clone)]
pub struct Plan {
    pub digest: Digest,
    pub platform: Option<Digest>,
    pub blobs: Vec<Descriptor>,
}

/// The manifests of the image `digest` names, in the Store, pinned for
/// the attempt, and its plan.
///
/// 1. The manifest is the Store's when it holds it, else the
///    supplier's, found to be the digest's and written.
/// 2. An index is resolved to the manifest it lists for this
///    provider's platform — see [`select`] — fetched the same way; an
///    index with none is [`Fetch::Malformed`], and so is a platform
///    manifest that is an index itself.
/// 3. The image manifest's config and layers are the plan's blobs;
///    none of them is fetched here.
pub async fn plan<S: Supplier>(store: &Store, attempt: Attempt, supplier: &S, digest: &Digest) -> Result<Plan, Fetch> {
    let body = manifest(store, attempt, supplier, digest).await?;
    let (platform, image) = match Parsed::parse(&body).ok_or(Fetch::Malformed)? {
        Parsed::Index(entries) => {
            let entry = select(&entries).ok_or(Fetch::Malformed)?;
            let platform = entry.descriptor.digest.clone();
            let body = manifest(store, attempt, supplier, &platform).await?;
            (Some(platform), Parsed::parse(&body).ok_or(Fetch::Malformed)?)
        }
        image => (None, image),
    };
    let Parsed::Image { config, layers } = image else {
        return Err(Fetch::Malformed);
    };
    let mut blobs = Vec::with_capacity(1 + layers.len());
    blobs.push(config);
    blobs.extend(layers);
    Ok(Plan {
        digest: digest.clone(),
        platform,
        blobs,
    })
}

/// The image `digest` names, planned at the platforms a push asks
/// for: what its manifest names, and one [`Plan`] per image manifest
/// to bring in.
#[derive(Debug, Clone)]
pub struct Planned {
    /// The platforms the manifest names, each once, in its order.
    pub named: Vec<String>,
    /// One plan per image manifest of a platform asked for. For an
    /// index, each entry of a platform asked for, the plan's
    /// `platform` its manifest; for an image that is not an index,
    /// the one plan, with none.
    pub parts: Vec<Plan>,
}

impl Planned {
    /// The blobs across every part, each distinct one once, with the
    /// size its descriptor declares: what a push asks room for before
    /// any of them moves — see [`Store::make_room`], which counts those
    /// the Store does not hold.
    pub fn wanted(&self) -> HashMap<String, u64> {
        self.parts.iter().flat_map(|part| &part.blobs).map(|blob| (blob.digest.to_string(), blob.size)).collect()
    }
}

/// The manifests of the image `digest` names, in the Store, pinned for
/// the attempt, and its plans at the platforms `wanted` — what a push
/// brings in. The rules:
///
/// 1. The manifest is the Store's when it holds it, else the
///    supplier's, found to be the digest's and written.
/// 2. **An index.** Every platform wanted is the platform of at least
///    one entry, or the whole is [`Fetch::PlatformNotFound`] and no
///    platform manifest is fetched. Every entry of a platform wanted
///    is planned, its manifest fetched the same way; an entry that is
///    an index itself is [`Fetch::Malformed`].
/// 3. **An image that is not an index.** Its one platform is the one
///    its config states, so the config is fetched here, a blob as
///    every config is, verified and kept, with `fetched` told of it as
///    [`fill`] tells; `wanted` is exactly that platform, or the whole
///    is [`Fetch::PlatformNotFound`]. A config that states none, or
///    one of more than [`MAX_VALUE_SIZE`] bytes, is
///    [`Fetch::Malformed`].
/// 4. No layer is fetched here.
pub async fn plans<S, F, T>(store: &Store, attempt: Attempt, supplier: &S, digest: &Digest, wanted: &[String], fetched: F) -> Result<Planned, Fetch>
where
    S: Supplier,
    F: FnMut(&Descriptor, u64) -> T,
    T: Future<Output = ()>,
{
    let body = manifest(store, attempt, supplier, digest).await?;
    match Parsed::parse(&body).ok_or(Fetch::Malformed)? {
        Parsed::Index(entries) => {
            let named = manifest::named(&entries);
            if wanted.iter().any(|platform| !named.contains(platform)) {
                return Err(Fetch::PlatformNotFound);
            }
            let mut parts = Vec::new();
            for entry in entries.iter().filter(|entry| wanted.contains(&entry.platform())) {
                let platform = entry.descriptor.digest.clone();
                let body = manifest(store, attempt, supplier, &platform).await?;
                let Parsed::Image { config, layers } = Parsed::parse(&body).ok_or(Fetch::Malformed)? else {
                    return Err(Fetch::Malformed);
                };
                let mut blobs = Vec::with_capacity(1 + layers.len());
                blobs.push(config);
                blobs.extend(layers);
                parts.push(Plan { digest: digest.clone(), platform: Some(platform), blobs });
            }
            Ok(Planned { named, parts })
        }
        Parsed::Image { config, layers } => {
            // Read whole, so its size is held first.
            if config.size > MAX_VALUE_SIZE as u64 {
                return Err(Fetch::Malformed);
            }
            blob(store, attempt, supplier, &config, fetched).await?;
            let stated = store.read_blob(&config.digest).await.ok_or(Fetch::Unavailable)?;
            let platform = manifest::config_platform(&stated).ok_or(Fetch::Malformed)?;
            if wanted.len() != 1 || wanted[0] != platform {
                return Err(Fetch::PlatformNotFound);
            }
            let mut blobs = Vec::with_capacity(1 + layers.len());
            blobs.push(config);
            blobs.extend(layers);
            Ok(Planned { named: vec![platform], parts: vec![Plan { digest: digest.clone(), platform: None, blobs }] })
        }
    }
}

/// The manifests of the image `digest` names, in the Store, pinned for
/// the attempt, and its plan at the `platform` a proof names — what a
/// proof over an image a registry serves brings in. `None` is a
/// `platform` that breaks the rule of [`Store::prove`]:
///
/// 1. The manifest is the Store's when it holds it, else the
///    supplier's, found to be the digest's and written.
/// 2. An index takes a `platform`, which is one of the manifests it
///    lists, fetched the same way, and an image manifest; an image
///    manifest takes none. Either broken is `None`, and nothing more
///    is fetched.
/// 3. The image manifest's config and layers are the plan's blobs;
///    none of them is fetched here.
pub async fn plan_at<S: Supplier>(store: &Store, attempt: Attempt, supplier: &S, digest: &Digest, platform: Option<&Digest>) -> Result<Option<Plan>, Fetch> {
    let body = manifest(store, attempt, supplier, digest).await?;
    let image = match (Parsed::parse(&body).ok_or(Fetch::Malformed)?, platform) {
        (Parsed::Index(entries), Some(platform)) => {
            if !entries.iter().any(|entry| &entry.descriptor.digest == platform) {
                return Ok(None);
            }
            let body = manifest(store, attempt, supplier, platform).await?;
            Parsed::parse(&body).ok_or(Fetch::Malformed)?
        }
        (image @ Parsed::Image { .. }, None) => image,
        _ => return Ok(None),
    };
    let Parsed::Image { config, layers } = image else {
        return Ok(None);
    };
    let mut blobs = Vec::with_capacity(1 + layers.len());
    blobs.push(config);
    blobs.extend(layers);
    Ok(Some(Plan {
        digest: digest.clone(),
        platform: platform.cloned(),
        blobs,
    }))
}

/// One manifest, the Store's or the supplier's, pinned.
async fn manifest<S: Supplier>(store: &Store, attempt: Attempt, supplier: &S, digest: &Digest) -> Result<Vec<u8>, Fetch> {
    store.pin(attempt, digest).await;
    if let Some(body) = store.read_blob(digest).await {
        return Ok(body);
    }
    let body = supplier.manifest(digest).await.map_err(Fetch::Supplier)?.ok_or(Fetch::Unavailable)?;
    if !store.write_bytes(attempt, digest, &body).await? {
        return Err(Fetch::Corrupt);
    }
    Ok(body.to_vec())
}

/// Every blob of the plan the Store does not hold, fetched from the
/// supplier, verified and written, pinned for the attempt — `fetched`
/// told of each with its size, in the plan's order; a blob the Store
/// holds is pinned and not asked for. A blob whose bytes are not its
/// digest's is [`Fetch::Corrupt`]; one not of its declared size,
/// [`Fetch::Malformed`].
pub async fn fill<S, F, T>(store: &Store, attempt: Attempt, supplier: &S, plan: &Plan, mut fetched: F) -> Result<(), Fetch>
where
    S: Supplier,
    F: FnMut(&Descriptor, u64) -> T,
    T: Future<Output = ()>,
{
    for one in &plan.blobs {
        blob(store, attempt, supplier, one, &mut fetched).await?;
    }
    Ok(())
}

/// One blob, as [`fill`] brings each in. No more of it is written than
/// its descriptor declares: what goes on past that is
/// [`Fetch::Malformed`], and no further piece is taken.
async fn blob<S, F, T>(store: &Store, attempt: Attempt, supplier: &S, blob: &Descriptor, mut fetched: F) -> Result<(), Fetch>
where
    S: Supplier,
    F: FnMut(&Descriptor, u64) -> T,
    T: Future<Output = ()>,
{
    if store.hold(attempt, &blob.digest).await.is_some() {
        return Ok(());
    }
    let pieces = supplier.blob(&blob.digest).await.map_err(Fetch::Supplier)?.ok_or(Fetch::Unavailable)?;
    let taken = AtomicU64::new(0);
    let declared = pieces.take_while(|piece| {
        let size = piece.len() as u64;
        std::future::ready(taken.fetch_add(size, Ordering::Relaxed) + size <= blob.size)
    });
    let written = store.write_stream(attempt, &blob.digest, declared).await?;
    if taken.load(Ordering::Relaxed) > blob.size {
        return Err(Fetch::Malformed);
    }
    let size = written.ok_or(Fetch::Corrupt)?;
    if size != blob.size {
        return Err(Fetch::Malformed);
    }
    fetched(blob, size).await;
    Ok(())
}

/// A nonce for one check: 32 bytes from the operating system's
/// cryptographic source, drawn for this check and used for no other.
pub fn nonce() -> Result<[u8; 32], Error> {
    let mut nonce = [0u8; 32];
    getrandom::fill(&mut nonce).map_err(|error| Error::Random(error.to_string()))?;
    Ok(nonce)
}

/// The nonce check of
/// [`prove`](diverge_sdk::shared::containers::oci::prove), made of the
/// caller over the image `plan` names, whose every part is in the
/// Store: a fresh nonce sent — the image is the scope's own, the one
/// the run or the push names — with, for an index, the platform this
/// provider took from it; the caller's answer compared with the Store's own proof over
/// its own bytes. `true` only for two equal proofs; an empty finish, a
/// malformed answer, a different value, or a part the Store does not
/// hold is `false`.
pub async fn check(store: &Store, source: &ImageSource, plan: &Plan) -> Result<bool, Error> {
    let nonce = nonce()?;
    let request = oci::prove::request::Request {
        platform: plan.platform.as_ref().map(Digest::to_string),
        nonce,
    };
    let (theirs, ours) = futures_util::future::join(
        source.prove(&request),
        store.prove(&nonce, &plan.digest, plan.platform.as_ref()),
    )
    .await;
    Ok(matches!((theirs, ours?), (Some(theirs), Some(ours)) if theirs == ours))
}

/// The caller, over a run's or a push's scope: its manifests and
/// blobs by digest.
impl Supplier for ImageSource {
    async fn manifest(&self, digest: &Digest) -> Result<Option<Bytes>, String> {
        Ok(ImageSource::manifest(self, &digest.to_string()).await.map(|manifest| manifest.body))
    }

    async fn blob(&self, digest: &Digest) -> Result<Option<Supplied>, String> {
        Ok(ImageSource::blob(self, &digest.to_string()).await.map(|blob| Box::pin(blob) as Supplied))
    }
}

/// One repository of a registry the provider uses, through the
/// [`RegistryClient`].
pub struct Repository<'a> {
    pub client: &'a RegistryClient,
    pub host: &'a str,
    pub name: &'a str,
}

impl Supplier for Repository<'_> {
    async fn manifest(&self, digest: &Digest) -> Result<Option<Bytes>, String> {
        self.client.manifest(self.host, self.name, &digest.to_string()).await
    }

    async fn blob(&self, digest: &Digest) -> Result<Option<Supplied>, String> {
        self.client.blob(self.host, self.name, &digest.to_string()).await
    }
}
