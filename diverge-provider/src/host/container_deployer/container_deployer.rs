//! The deployer.

use diverge_sdk::shared::Identity;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::protocol::caller::Caller;
use crate::protocol::container_deployer::{self, Deployed, Refused};
use crate::protocol::deployment::Deployment;

use super::abandoned::{Unclaimed, to_the_end};
use super::deploy::deploy;
use super::info::read_file;
use crate::protocol::image_info::ImageInfo;
use super::tool_path;
use super::{Container, Error, Images, Shared, name_ok};
use crate::host::Limit;
use crate::host::image_manager::Store;
use crate::host::image_registry::ImageRegistry;
use crate::config::containers::Containers;
use crate::config::podman::Podman;
use crate::host::tools::podman;
use diverge_sdk::shared::containers::request::Image;
use tokio::sync::RwLock;

/// The provider's container deployer: podman, with the caps, the
/// image cache, and the way to the registry.
///
/// A provider has one exactly where it uses podman — see
/// [`Config::podman_in_use`](crate::config::Config::podman_in_use) —
/// and what of it is there follows what the provider uses podman for:
///
/// - with a `containers` section or an `images` section: podman's
///   storage, the machine on the hosts with one, the auth file, the
///   image cache, the registry and the tunnel
///   to it, and the sweep of an earlier life. An
///   `images::read` needs each, as a run does;
/// - with a `containers` section only: the proxy binary, which a
///   container is handed, and the `memory` cap. Without the section
///   there is no proxy path and the cap is `0`, and no run reaches
///   the deployer, every one having been answered `Unsupported`.
#[derive(Debug)]
pub struct ContainerDeployer {
    /// The `podman` section: the registries, and where podman's data
    /// is.
    pub(super) podman: Podman,
    /// The proxy binary on this host, as podman is handed it for the
    /// bind: the host path on Linux, the machine's view elsewhere.
    /// `None` where the provider runs no containers, and the binary
    /// was not looked for.
    pub(super) proxy_path: Option<String>,
    /// What this run of the provider keeps on disk, `run/`, on this
    /// host.
    pub(super) run_dir: PathBuf,
    /// The Store: where a caller's own images are looked for first,
    /// and where every blob taken from a caller is kept for its proof.
    /// Where the configuration names none, a Store of the deployer's
    /// own with no room, which no identity owns anything in.
    pub(super) store: Arc<Store>,
    /// The provider's registry, which mints a token for every pull from
    /// the Store or from a caller.
    pub(super) registry: Arc<ImageRegistry>,
    /// The port podman reaches the provider's registry at: the
    /// registry's own on Linux, where podman pulls on this host; the
    /// tunnel's elsewhere, inside the machine, where podman pulls.
    pub(super) registry_port: u16,
    /// The label every container of this provider carries,
    /// `diverge.provider=<dir>`, for the cleanup of an earlier life.
    pub(super) label: String,
    /// The caps and the image cache, shared with every container.
    pub(super) shared: Arc<Shared>,
    /// The way into the podman machine, on the hosts with one.
    #[cfg(not(target_os = "linux"))]
    pub(super) tunnel: super::Tunnel,
}

impl ContainerDeployer {
    /// A deployer over the `podman` section and the `containers`
    /// section, absent where the provider runs none, with `dir` the
    /// provider's directory, `registry` its
    /// image registry, and
    /// `store` the Store the registry serves. Made ready here: podman
    /// found to be a version the provider runs with, before anything
    /// else is asked of it; on Linux the
    /// provider found to be root, and on the hosts with a machine the
    /// machine brought to what the configuration says, seeing `dir` and
    /// the executable's directory, and the podman
    /// inside it found to be such a version too, next, since
    /// everything after asks podman; the proxy
    /// binary found beside the executable, where the provider runs
    /// containers; `run/`
    /// made; every container
    /// of an earlier life of this provider swept away;
    /// and, on the hosts with a machine, the tunnel opened. Each
    /// beside the others where nothing orders them.
    pub async fn new(
        podman: Podman,
        containers: Option<Containers>,
        dir: PathBuf,
        registry: Arc<ImageRegistry>,
        store: Arc<Store>,
    ) -> Result<Self, Error> {
        super::version::ensure().await?;
        let proxy = proxy_beside_executable()?;
        #[cfg(target_os = "linux")]
        super::root::ensure().await?;
        #[cfg(not(target_os = "linux"))]
        {
            let mut shares = vec![dir.clone()];
            if let Some(beside) = proxy.parent() {
                shares.push(beside.to_path_buf());
            }
            super::machine::ensure(containers.as_ref().map(|containers| containers.memory), &podman.storage_path, &shares).await?;
            super::version::ensure_machine().await?;
        }
        let label = format!("diverge.provider={}", dir.display());
        let run_dir = dir.join("run");
        tokio::fs::create_dir_all(&run_dir).await?;
        let proxy_path = match &containers {
            Some(_) => Some(proxy_present(&proxy).await?),
            None => None,
        };
        sweep_all(&label).await?;
        // After the sweep, which removed every container an earlier
        // life left: the disk caps no layer holds any more lifted,
        // before anything makes a layer.
        podman::sweep_caps().await;
        #[cfg(not(target_os = "linux"))]
        let tunnel = super::Tunnel::open(&run_dir, registry.address()).await?;
        #[cfg(not(target_os = "linux"))]
        let registry_port = tunnel.port();
        #[cfg(target_os = "linux")]
        let registry_port = registry.address().port();
        Ok(ContainerDeployer {
            shared: Arc::new(Shared {
                disk: Limit::new(containers.as_ref().map_or(0, |containers| containers.container_overlay_disk)),
                memory: Limit::new(containers.as_ref().map_or(0, |containers| containers.memory)),
                images: Images::new(podman.image_cache_disk),
                open: RwLock::new(true),
            }),
            podman,
            proxy_path,
            run_dir,
            store,
            registry,
            registry_port,
            label,
            #[cfg(not(target_os = "linux"))]
            tunnel,
        })
    }

    /// Everything of this provider's that podman or the host still
    /// holds, gone: every container carrying its label removed at
    /// once. What the construction does, and what a
    /// shutdown does after the connections are gone. No container is
    /// made from here on, and one in the making is waited for, so none
    /// comes up behind the sweep. A refusal is not
    /// reported, since there is nobody to report it to.
    pub async fn sweep(&self) {
        *self.shared.open.write().await = false;
        let _ = sweep_all(&self.label).await;
    }

    /// The podman machine stopped, on the hosts that have one: what a
    /// shutdown does after its [`sweep`](Self::sweep), so that a
    /// provider that is not running leaves no machine running. On
    /// Linux there is no machine, and this does nothing. A refusal is
    /// not reported, since there is nobody to report it to; the next
    /// start starts the machine or finds it running, either way.
    pub async fn stop_machine(&self) {
        #[cfg(not(target_os = "linux"))]
        let _ = super::machine::stop().await;
    }

    /// Whether a container runs the image with `id` now.
    pub async fn running_image(&self, id: &str) -> bool {
        self.shared.images.running(id).await
    }

    /// The image with `id` was removed from the cache by something
    /// other than its trim — a delete: nothing of it
    /// is recorded any more.
    pub async fn forget_image(&self, id: &str) {
        self.shared.images.forget(id).await;
    }

    /// What remains of the `memory` cap, in BYTES, as of now: what a
    /// run's `memory` could still be, reckoned against what the
    /// running containers reserved and not against the host's free
    /// memory.
    pub fn memory_room(&self) -> u64 {
        self.shared.memory.room()
    }

    /// What remains of the `container_overlay_disk` cap, in BYTES, as
    /// of now: what a run's `disk` could still be.
    pub fn disk_room(&self) -> u64 {
        self.shared.disk.room()
    }
}

/// The deployer a provider that uses no podman has: none. A run is
/// answered `Unsupported` before it reaches a deployer, and so is an
/// `images::read` on a provider with neither a Store nor a registry,
/// which is every provider without podman; either arriving here all
/// the same is [`Error::NoPodman`].
impl container_deployer::ContainerDeployer for Option<Arc<ContainerDeployer>> {
    type Container = Container;
    type Error = Error;

    /// Every reference's name checked as a repository path; then the
    /// deploy — the image obtained, and the
    /// container run — with the source the image was taken from, done
    /// to its end whether or not the caller waits, and stopped where
    /// it does not: see [`to_the_end`] and [`Unclaimed`]. A
    /// failed nonce check is [`Refused::ProofFailed`].
    async fn deploy(
        &self,
        client_identity: &Identity,
        deployment: &Deployment,
        image: &Image,
        caller: &Caller,
    ) -> Result<Deployed<Container>, Refused<Error>> {
        match self {
            Some(deployer) => {
                if let Some(reference) = image.references.iter().find(|reference| !name_ok(&reference.name)) {
                    return Err(Refused::Error(Error::Name(reference.name.clone())));
                }
                let (deployer, client_identity, deployment, image, caller) = (Arc::clone(deployer), client_identity.clone(), deployment.clone(), image.clone(), caller.clone());
                let deployed = to_the_end(|waited| async move {
                    let (container, source) = deploy(&deployer, &client_identity, &deployment, &image, &caller, &waited).await?;
                    Ok((Unclaimed::new(container), source))
                })
                .await;
                match deployed {
                    Ok((container, source)) => match container.claim() {
                        Some(container) => Ok(Deployed { container, source }),
                        None => Err(Refused::Error(Error::Unfinished)),
                    },
                    Err(Error::ProofFailed) => Err(Refused::ProofFailed),
                    Err(error) => Err(Refused::Error(error)),
                }
            }
            None => Err(Refused::Error(Error::NoPodman)),
        }
    }

    /// The image obtained as a deploy obtains it, less the caller, and
    /// the file copied out of a container made of it and never started,
    /// which is done to its end too.
    async fn read_file(&self, client_identity: &Identity, image: &Image, file: &str) -> Result<ImageInfo, Error> {
        match self {
            Some(deployer) => {
                let (deployer, client_identity, image, file) = (Arc::clone(deployer), client_identity.clone(), image.clone(), file.to_string());
                to_the_end(|_| async move { read_file(&deployer, &client_identity, &image, &file).await }).await
            }
            None => Err(Error::NoPodman),
        }
    }
}

/// Where `diverge-container-proxy` is: beside the provider's
/// executable.
fn proxy_beside_executable() -> Result<PathBuf, Error> {
    let executable = std::env::current_exe()?;
    Ok(executable
        .parent()
        .map(|dir| dir.join("diverge-container-proxy"))
        .unwrap_or_else(|| PathBuf::from("diverge-container-proxy")))
}

/// The proxy, which has to be there, as podman is handed it.
async fn proxy_present(proxy: &Path) -> Result<String, Error> {
    if tokio::fs::metadata(proxy).await.is_err() {
        return Err(Error::Missing(proxy.to_path_buf()));
    }
    Ok(tool_path(proxy))
}

/// Every container carrying `label` removed at once.
async fn sweep_all(label: &str) -> Result<(), Error> {
    let orphans = podman::containers(label).await.map_err(Error::Podman)?;
    if !orphans.is_empty() {
        podman::lift_caps(&orphans.iter().map(String::as_str).collect::<Vec<_>>()).await;
        let mut args = vec!["rm", "--force", "--time", "0"];
        args.extend(orphans.iter().map(String::as_str));
        podman::podman(args)
            .await
            .map_err(Error::Podman)?
            .require("podman", |status| status.success())
            .map_err(Error::Podman)?;
    }
    Ok(())
}
