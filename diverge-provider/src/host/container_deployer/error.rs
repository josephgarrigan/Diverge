//! Why a container is not running, or why the deployer could not be
//! made.

use std::fmt;
use std::io;
use std::path::PathBuf;

use diverge_sdk::shared::error;
use serde_json::json;

use crate::host::image_manager;
use crate::host::image_registry;
use crate::host::tools;
use crate::host::tools::podman;

/// What [`ContainerDeployer`](super::ContainerDeployer) fails with:
/// a request refused before anything ran, a tool that refused, or
/// what could not be made when the provider started.
#[derive(Debug)]
pub enum Error {
    /// A reference's name is not a repository path: a segment that is
    /// not lowercase letters, digits and single separators, or an
    /// empty one. Refused, never normalized, since it lands in a URL.
    Name(String),
    /// The image is nowhere the provider looks: not in the caller's
    /// Store, not in any referenced registry it uses, and not with the
    /// caller — or the caller said it held the image and did not
    /// supply a part of it.
    Unavailable {
        /// The digest asked for.
        digest: String,
    },
    /// The caller supplied a manifest the provider does not take, or
    /// bytes that are not their digest's.
    Malformed {
        /// The digest asked for.
        digest: String,
    },
    /// The caller supplied the image and did not prove that it holds
    /// it: what the run answers as `ProofFailed`.
    ProofFailed,
    /// The Store could not be read or written.
    Store(image_manager::Error),
    /// The provider's registry could not mint a token.
    Registry(image_registry::Error),
    /// What is reserved of `container_overlay_disk` would pass it with
    /// this run's `disk`.
    Disk,
    /// The running containers' `memory` would pass `memory` with this
    /// one.
    Memory,
    /// The image could not be pulled.
    Pull(tools::Error),
    /// The image store is over `image_cache_disk` with this image in
    /// it, and nothing more can be removed.
    ImageCache,
    /// `podman run` refused.
    Run(tools::Error),
    /// The container's program ended, with this status, before the
    /// proxy beside it answered.
    Exited(i64),
    /// The proxy inside the container ended before it answered.
    Proxy,
    /// Podman could not be asked something.
    Podman(tools::Error),
    /// The tunnel into the podman machine could not be opened, or is
    /// gone.
    Tunnel,
    /// The host's `ssh` could not be started for the tunnel.
    Ssh(tools::Error),
    /// The provider is stopping, and makes no container.
    Stopping,
    /// The work was not done to its end.
    Unfinished,
    /// A file of the provider's could not be written or read.
    Io(io::Error),
    /// The proxy binary is not beside the provider's executable.
    Missing(PathBuf),
    /// Podman keeps the machine's files somewhere other than under
    /// the storage path every invocation told it, and this is where
    /// it keeps the machine's SSH key.
    Machine(PathBuf),
    /// Podman is a version earlier than the provider requires: which
    /// one it is, and whether it is the podman inside the machine or
    /// the one on the host.
    Old {
        /// Whether it is the one inside the machine.
        machine: bool,
        /// The version it is.
        found: podman::Version,
    },
    /// No version could be read from what podman answered when asked
    /// which it is: what it answered, and whether it is the podman
    /// inside the machine or the one on the host.
    Unversioned {
        /// Whether it is the one inside the machine.
        machine: bool,
        /// What it answered.
        answer: String,
    },
    /// On Linux, the provider is not running as root, and podman run
    /// from its account would not be rootful.
    Root,
    /// The provider uses no podman — it has neither a `containers`
    /// section nor an `images` section — or runs no containers, and
    /// was asked for what needs one.
    NoPodman,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Name(name) => write!(f, "the image name `{name}` is not a repository path"),
            Error::Unavailable { digest } => {
                write!(f, "the image `{digest}` is nowhere the provider looks")
            }
            Error::Malformed { digest } => write!(f, "the caller supplied the image `{digest}` malformed"),
            Error::ProofFailed => f.write_str("the caller did not prove that it holds the image"),
            Error::Store(error) => write!(f, "the Store could not be used: {error}"),
            Error::Registry(error) => write!(f, "the registry could not serve the pull: {error}"),
            Error::Disk => write!(f, "the provider's overlay disk has no room for the run's disk"),
            Error::Memory => write!(f, "the running containers have the provider's memory"),
            Error::Pull(error) => write!(f, "the image could not be pulled: {error}"),
            Error::ImageCache => write!(f, "the image cache is full"),
            Error::Run(error) => write!(f, "the container could not be started: {error}"),
            Error::Exited(status) => write!(f, "the container's program exited with status {status} before it registered"),
            Error::Proxy => write!(f, "the proxy ended before it listened"),
            Error::Podman(error) => write!(f, "podman could not be asked: {error}"),
            Error::Tunnel => write!(f, "the tunnel into the podman machine is not open"),
            Error::Ssh(error) => write!(f, "the tunnel could not be started: {error}"),
            Error::Stopping => f.write_str("the provider is stopping"),
            Error::Unfinished => f.write_str("the container was not made: the work ended part way"),
            Error::Io(error) => write!(f, "a file of the provider could not be used: {error}"),
            Error::Missing(path) => write!(f, "the proxy is not at `{}`", path.display()),
            Error::Machine(path) => write!(
                f,
                "podman keeps the machine's SSH key at `{}`, not under the storage path it was given",
                path.display()
            ),
            Error::Old { machine, found } => write!(
                f,
                "{} is version {found}, and the provider requires {} or later",
                which(*machine),
                podman::REQUIRED
            ),
            Error::Unversioned { machine, answer } => write!(
                f,
                "the version of {} could not be read from `{answer}`, and the provider requires {} or later",
                which(*machine),
                podman::REQUIRED
            ),
            Error::Root => write!(f, "the provider is not root, and podman on this host is run as the provider"),
            Error::NoPodman => write!(f, "the provider runs no containers"),
        }
    }
}

/// The podman a refusal is about, named: the one inside the machine,
/// or the one on the host.
fn which(machine: bool) -> &'static str {
    if machine { "podman inside the machine" } else { "podman" }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Stopping | Error::Unfinished | Error::Name(_) => None,
            Error::Unavailable { .. } => None,
            Error::Malformed { .. } => None,
            Error::ProofFailed => None,
            Error::Store(error) => Some(error),
            Error::Registry(error) => Some(error),
            Error::Disk => None,
            Error::Memory => None,
            Error::Pull(error) => Some(error),
            Error::ImageCache => None,
            Error::Run(error) => Some(error),
            Error::Exited(_) => None,
            Error::Proxy => None,
            Error::Podman(error) => Some(error),
            Error::Tunnel => None,
            Error::Ssh(error) => Some(error),
            Error::Io(error) => Some(error),
            Error::Missing(_) => None,
            Error::Machine(_) => None,
            Error::Old { .. } => None,
            Error::Unversioned { .. } => None,
            Error::Root => None,
            Error::NoPodman => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

/// What the protocol puts on the wire for one of these.
///
/// ```json
/// {"kind":"disk","error":"the provider's overlay disk has no room for the run's disk"}
/// ```
impl From<Error> for error::Error {
    fn from(error: Error) -> Self {
        let kind = match &error {
            Error::Name(_) => "name",
            Error::Unavailable { .. } => "unavailable",
            Error::Malformed { .. } => "malformed",
            Error::ProofFailed => "proof_failed",
            Error::Store(_) => "store",
            Error::Registry(_) => "registry",
            Error::Disk => "disk",
            Error::Memory => "memory",
            Error::Pull(_) => "pull",
            Error::ImageCache => "image_cache",
            Error::Run(_) => "run",
            Error::Exited(_) => "exited",
            Error::Proxy => "proxy",
            Error::Podman(_) => "podman",
            Error::Tunnel => "tunnel",
            Error::Ssh(_) => "ssh",
            Error::Stopping => "stopping",
            Error::Unfinished => "unfinished",
            Error::Io(_) => "io",
            Error::Missing(_) => "missing",
            Error::Machine(_) => "machine",
            Error::Old { .. } => "podman_version",
            Error::Unversioned { .. } => "podman_version",
            Error::Root => "root",
            Error::NoPodman => "no_podman",
        };
        error::Error(json!({
            "kind": kind,
            "error": error.to_string(),
        }))
    }
}
