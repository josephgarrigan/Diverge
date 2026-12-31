//! What every connection is served with.

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;

use futures_util::future::{self, Either};
use tokio::net::TcpListener;
use tokio::sync::watch;

use diverge_sdk::shared::Identity;
use diverge_sdk::wire::connection::Connection;
use diverge_sdk::wire::handshake::{self, Handshook};
use crate::protocol::directory::Directory;
use crate::protocol::exposures::Exposures;
use crate::protocol::generations::{Ended, Generations, Member};
use crate::protocol::changes::Changes;
use crate::protocol::handle::handle;
use diverge_sdk::provider::endpoints::info::server::response::Capabilities;
use super::capabilities::{capabilities, registries};
use diverge_sdk::wire::server::session::Session;

use crate::config::Config;
use crate::config::images::Images;

use super::Error;
use crate::host::capacity_reporter::CapacityReporter;
use crate::host::container_deployer::ContainerDeployer;
use crate::host::expose;
use crate::host::image_manager::{ImageManager, Store};
use crate::host::image_registry::ImageRegistry;
use crate::host::registry_client::RegistryClient;
use crate::host::tools::podman;
use crate::host::authenticator::ProviderAuthenticator;
use crate::log::Log;

/// The provider's pieces, built once and shared by every connection:
/// the protocol takes each behind an `Arc`, and the directory of running
/// containers is one per
/// provider by the protocol's own rule, since a connector on one
/// connection names a container run on
/// another.
#[derive(Debug)]
pub struct Provider {
    /// The provider's side of every handshake: its own tokens, and the
    /// identities it serves.
    pub(super) authenticator: Arc<ProviderAuthenticator>,
    /// The deployer, held to the end so its tunnel lives as long:
    /// `None` on a provider that uses no podman.
    pub(super) deployer: Arc<Option<Arc<ContainerDeployer>>>,
    /// The Store's manager, which is the OCI store too: the image
    /// served to a caller's pull, held and proven from one
    /// resolution.
    images: Arc<ImageManager>,
    /// The running containers, one map for the provider.
    directory: Arc<Directory>,
    /// Every connection being served, by its identity, and the
    /// generation each stated: one record for the provider.
    generations: Arc<Generations>,
    /// Every path exposed through the provider, one map for the
    /// provider: `None` on a provider with no `expose` section,
    /// which exposes nothing.
    exposures: Option<Arc<Exposures>>,
    /// Where exposures are served, on a provider that exposes: see
    /// [`Exposing`].
    pub(super) exposing: Option<Exposing>,
    /// Every change to any caller's images, for the listings open.
    image_changes: Arc<Changes>,
    /// What this provider holds out, answered by `info` and enforced
    /// by every handler: read off the configuration once.
    capabilities: Arc<Capabilities>,
    /// How much a caller may still use, answered by `capacity`: the
    /// stores and the deployer's caps, asked as of each answer.
    capacity: Arc<CapacityReporter>,
    /// The provider's log: see [`Log`].
    pub(super) log: Arc<Log>,
    /// The provider's stop: sent `true` by a loopback `POST /stop`
    /// (see [`stop`](super::stop)), or by the signal, and read by the
    /// listener, which drains on it, and by every connection, which
    /// closes on it. Made by [`run`](super::run) and held here so a
    /// handler can reach it.
    pub stop: watch::Sender<bool>,
}

impl Provider {
    /// Everything made, in the order its parts depend on each other:
    /// the provider's disk readied — `dir`, `<root>/provider/`, with
    /// `run/`, podman's `storage_path` and the Store's directory
    /// made; the Store, where the configuration names one — else
    /// the deployer's own under `run/`, with no room — made and its
    /// `tmp/` swept first of all, since the registry serves it; then, on a provider that uses podman and on no other
    /// — see [`Config::podman_in_use`] — podman told where its data
    /// is, the registry started, since the deployer mints its tokens
    /// and holds it for its life, and the deployer, which
    /// brings the machine up, sweeps an earlier life away
    /// and opens the tunnel; the capacity reporter, given the
    /// store and the deployer; the registry client, ONE
    /// for the provider, which a push and a pull both fetch with;
    /// the image manager — the OCI store too — given the store, the blob store, the deployer and
    /// the registry client; the directory; and, where the
    /// configuration has an `expose` section, the exposures, their
    /// base URLs beneath the section's `url`. The store is handed to
    /// the registry, the deployer, the reporter and the manager, and
    /// the blob store to the registry, the deployer and the manager.
    /// `stop` is the caller's, made before anything here, so
    /// the signal and the stop route send on the one sender.
    /// `authenticator` is the provider's side of every handshake, made
    /// already.
    pub async fn start(config: Config, dir: PathBuf, stop: watch::Sender<bool>, authenticator: Arc<ProviderAuthenticator>) -> Result<Self, Error> {
        Provider::start_with(config, dir, stop, authenticator, None).await
    }

    /// [`start`](Self::start), with the base URL of an identity said
    /// by `base` where it is given: see [`Base`]. `None` is the
    /// provider's own, [`expose::base`].
    pub async fn start_with(config: Config, dir: PathBuf, stop: watch::Sender<bool>, authenticator: Arc<ProviderAuthenticator>, base: Option<Base>) -> Result<Self, Error> {
        ready(&config, &dir).await?;
        let log = Arc::new(Log::start(&dir, config.logging).await);
        log.say("the provider started".to_string());
        let capabilities = Arc::new(capabilities(&config));
        // The `expose` section, as `ready` took it: its URL, that
        // URL's own path, and its port.
        let exposing = config.expose.as_ref().and_then(|section| {
            let (url, prefix) = expose::address(&section.url).ok()?;
            Some(Exposing { url, prefix, port: section.port })
        });
        let exposures = exposing.as_ref().map(|exposing| {
            let url = exposing.url.clone();
            match base {
                Some(base) => Arc::new(Exposures::new(move |identity| base(&url, identity))),
                None => Arc::new(Exposures::new(move |identity| expose::base(&url, identity))),
            }
        });
        let podman_in_use = config.podman_in_use();
        let registries = registries(&config).to_vec();
        let store = config.images.as_ref().map(|images| Arc::new(Store::new(images)));
        // The Store the deployer and the registry keep every blob a
        // run takes from a caller in: the configured one, or — with no
        // `images` section — one of the deployer's own under `run/`,
        // with no room, which no identity owns anything in and whose
        // cache is trimmed as soon as it is written.
        let blobs = match &store {
            Some(store) => Arc::clone(store),
            None => Arc::new(Store::new(&Images {
                path: dir.join("run").join("images"),
                capacity: 0,
            })),
        };
        blobs.sweep().await.map_err(Error::Store)?;
        // Podman, and everything that is there for it — the registry
        // it pulls a caller's image from, and the deployer — only on
        // a provider that uses it: see `Config::podman_in_use`. One
        // that does not starts no podman here or after.
        let deployer = if podman_in_use {
            podman::configure(config.podman.storage_path.clone());
            let registry = Arc::new(ImageRegistry::start(Arc::clone(&blobs)).await.map_err(Error::Registry)?);
            Some(Arc::new(
                ContainerDeployer::new(config.podman, config.containers, dir, registry, Arc::clone(&blobs))
                    .await
                    .map_err(Error::Deployer)?,
            ))
        } else {
            None
        };
        let capacity = Arc::new(CapacityReporter::new(store.clone(), deployer.clone()));
        let client = Arc::new(RegistryClient::new(&registries).map_err(Error::RegistryClient)?);
        let images = Arc::new(ImageManager::new(store, blobs, deployer.clone(), client));
        let deployer = Arc::new(deployer);
        Ok(Provider {
            authenticator,
            deployer,
            images,
            directory: Arc::new(Directory::new()),
            generations: Arc::new(Generations::default()),
            exposures,
            exposing,
            image_changes: Arc::new(Changes::new()),
            capabilities,
            capacity,
            log,
            stop,
        })
    }

    /// A connection a peer dialled: its handshake as the connectee —
    /// see [`authenticator`](crate::host::authenticator) — and then the
    /// connection served under the peer's identity for as long as it
    /// lasts, beside every other connection of that identity. A
    /// handshake that fails closes the connection with nothing sent.
    pub async fn accept(&self, connection: Connection, address: IpAddr) {
        // Said before the handshake, so that one that never ends is a
        // line with nothing after it, and not no line at all.
        self.log.say(format!("{address} dialled in"));
        match handshake::accept(connection, &self.authenticator.admitting(), address).await {
            Ok(Handshook { connection, peer }) => self.connected(connection, peer, address, None).await,
            Err(error) => self.log.say(format!("{address} dialled in, and its handshake was not taken: {error}")),
        }
    }

    /// A connection past its handshake, under `peer`: the connection
    /// joined to the identity's others, served until it ends — by
    /// itself, by the provider's stop, or by the generations of its
    /// identity, see [`Generations`] — and taken out of them. `address`
    /// is the socket's other end, and `dialled` the address this
    /// provider dialled it at, when it did: what the provider's log
    /// says of the connection, and nothing else.
    pub async fn connected(&self, connection: Connection, peer: Identity, address: IpAddr, dialled: Option<String>) {
        let how = match &dialled {
            Some(target) => format!("dialled at {target}"),
            None => "dialled in".to_string(),
        };
        self.log.say(format!("{address} {how}, and its handshake was taken as {} {}", peer.issuer, peer.subject));
        let began = tokio::time::Instant::now();
        let member = self.generations.join(&peer).await;
        let ended = self.connection(connection, Arc::new(peer.clone()), &member, address).await;
        self.generations.leave(&member).await;
        match ended {
            Some(Ended::Superseded) => self.log.say(format!("{address} {} {} was ended for a connection of a newer generation", peer.issuer, peer.subject)),
            Some(Ended::Stale) => self.log.say(format!("{address} {} {} was ended for stating a stale generation", peer.issuer, peer.subject)),
            None => {}
        }
        self.log.say(format!("{address} {} {} disconnected after {}s", peer.issuer, peer.subject, began.elapsed().as_secs()));
    }

    /// One connection, served for as long as it lasts, or until the
    /// provider stops: the protocol's session over the socket and its
    /// `handle` with everything here, raced against `stop` turning
    /// `true`. Why it ended is not kept — a peer that broke the
    /// handshake's rule and a peer that hung up are both a connection
    /// that is over, and there is nowhere to say which.
    ///
    /// # The stop closes the socket
    ///
    /// The listener's drain waits only for HTTP requests in flight;
    /// an upgraded socket lives in its own task, and a dialled one in
    /// its dial's, and neither is the drain's to close. So the stop is
    /// read here, by every connection, and when it wins the race the
    /// `handle` in flight is dropped — the session with it, which is
    /// how the protocol ends a connection: every scope's feeds close,
    /// and the socket goes with the session. What the drop also takes
    /// is the handle's set of scopes, so a scope still being served
    /// is aborted rather than drained; the sweep that follows every
    /// stop removes every container of this provider by force, and the
    /// provider is dropped after it, so nothing a scope would have
    /// torn down outlives the stop.
    ///
    /// # Its identity's generations end it
    ///
    /// `member` told to end — a connection of its identity stated a
    /// newer generation, or it stated a stale one itself — ends it as
    /// the stop does: the `handle` in flight is dropped. Whether that
    /// is how it ended, and why, is the answer.
    async fn connection(&self, connection: Connection, client_identity: Arc<Identity>, member: &Member, address: IpAddr) -> Option<Ended> {
        let session = Session::new(connection, diverge_sdk::provider::endpoints::cancels);
        let mut stop = self.stop.subscribe();
        let serving = pin!(handle(
            session,
            client_identity,
            address,
            Arc::clone(&self.deployer),
            Arc::clone(&self.images),
            Arc::clone(&self.images),
            Arc::clone(&self.capacity),
            Arc::clone(&self.directory),
            Arc::clone(&self.image_changes),
            self.exposures.clone(),
            Arc::clone(&self.generations),
            member.clone(),
            Arc::clone(&self.capabilities),
            Arc::clone(&self.log),
        ));
        let stopping = pin!(async move {
            let _ = stop.wait_for(|stopped| *stopped).await;
        });
        let ended = pin!(member.ended());
        // The `handle` in flight is dropped as this returns, when the
        // stop or the generations won the race.
        match future::select(serving, future::select(stopping, ended)).await {
            Either::Left(_) | Either::Right((Either::Left(_), _)) => None,
            Either::Right((Either::Right((ended, _)), _)) => Some(ended),
        }
    }
}

impl Provider {
    /// The exposing port bound, on a provider that exposes; `None` on
    /// one that does not.
    pub(super) async fn bind_exposing(&self) -> Result<Option<TcpListener>, Error> {
        match (&self.exposures, &self.exposing) {
            (Some(_), Some(exposing)) => expose::bind(exposing.port).await.map(Some),
            _ => Ok(None),
        }
    }

    /// The exposing port, `listener`, served until `stop` says so, on a
    /// provider that exposes; done at once, with nothing listened on, on
    /// one that does not. See [`expose::listen`].
    pub(super) async fn expose(&self, listener: Option<TcpListener>, stop: watch::Receiver<bool>) -> Result<(), Error> {
        match (&self.exposures, &self.exposing, listener) {
            (Some(exposures), Some(exposing), Some(listener)) => expose::listen(Arc::clone(exposures), exposing.url.clone(), exposing.prefix.clone(), listener, stop).await,
            _ => Ok(()),
        }
    }
}

/// The base URL of an identity beneath the `expose` section's `url`,
/// for whoever builds on this crate and gives every identity a place
/// of its own choosing. The rules it is held to, which are those the
/// exposing listener reads a request by — see
/// [`route`](expose::route):
///
/// 1. It is the `url` it is given, a `/`, one segment, a `/`, and one
///    segment more, neither empty, and no trailing `/`.
/// 2. It is the same for the identity always, and another for every
///    other identity the provider admits.
pub type Base = Arc<dyn Fn(&str, &Identity) -> String + Send + Sync>;

/// Where a provider that exposes serves its exposures: the `expose`
/// section, as [`expose::address`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exposing {
    /// The section's `url`, with no trailing `/`: what every base URL
    /// begins with.
    pub url: String,
    /// That URL's own path, with no trailing `/`; empty where it has
    /// none.
    pub prefix: String,
    /// The section's `port`.
    pub port: u16,
}

/// The provider's disk, as its block names it: `dir` with `run/`
/// inside it, podman's `storage_path` — on a provider
/// that uses podman, and on no other — and the Store's directory made
/// if absent; a Store whose
/// capacity is `0` refused; an `expose` section whose `url` is not
/// one [`expose::address`] reads, or whose `port` is the provider's
/// own, refused. What the file said is the SDK's to read; what it names
/// here is the provider's to check.
async fn ready(config: &Config, dir: &Path) -> Result<(), Error> {
    let mut made = vec![dir.join("run")];
    if config.podman_in_use() {
        made.push(config.podman.storage_path.clone());
    }
    for made in made {
        tokio::fs::create_dir_all(&made).await.map_err(|source| Error::Directory(made, source))?;
    }
    if let Some(images) = &config.images {
        if images.capacity == 0 {
            return Err(Error::ImageCapacity(images.path.clone()));
        }
        tokio::fs::create_dir_all(&images.path)
            .await
            .map_err(|source| Error::Directory(images.path.clone(), source))?;
    }
    if let Some(section) = &config.expose {
        if let Err(refused) = expose::address(&section.url) {
            return Err(Error::ExposeUrl(section.url.clone(), refused));
        }
        if section.port == config.port {
            return Err(Error::ExposePort(section.port));
        }
    }
    Ok(())
}
