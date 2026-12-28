//! Why the provider could not start, or could not listen.

use std::fmt;
use std::io;
use std::path::PathBuf;

use diverge_sdk::file_lock;
use diverge_sdk::identities;

use crate::config;

use crate::host::container_deployer;
use crate::host::expose;
use crate::host::image_manager;
use crate::host::image_registry;

/// What [`run`](super::run) fails with: the configuration, the root's
/// lock, what it names on disk, a piece that could not be made, or
/// the port. A `main` returning one of
/// these prints it, and that is the one report a failed start gets,
/// so its `Debug` is its `Display`.
pub enum Error {
    /// The runtime could not be built.
    Runtime(io::Error),
    /// The root or the file could not be used.
    Config(config::Error),
    /// The root's lock file could not be taken, written or read.
    Lock(file_lock::Error),
    /// The root's identities could not be opened.
    Identities(identities::Error),
    /// The key-set cache could not be made.
    KeySets(identities::VerifyError),
    /// Another provider holds the root: the root, and the process id
    /// the holder left in the lock file, where it left one.
    Locked {
        /// The root held.
        root: PathBuf,
        /// The holder's process id, as it wrote it.
        holder: Option<String>,
    },
    /// A directory of the provider's could not be made.
    Directory(PathBuf, io::Error),
    /// The Store's capacity is `0`.
    ImageCapacity(PathBuf),
    /// The Store's folders could not be made ready.
    Store(image_manager::Error),
    /// The registry client could not be made.
    RegistryClient(String),
    /// The image registry could not start.
    Registry(image_registry::Error),
    /// The deployer could not be made: podman, its version, its machine, the proxy
    /// binary, or a file under `run/`.
    Deployer(container_deployer::Error),
    /// The port could not be bound.
    Bind(io::Error),
    /// The `expose` section's `url` is not one the provider takes,
    /// and why: it ends with `/`, or it is not an absolute `http` or
    /// `https` URL with a host and with no user, no query and no
    /// fragment.
    ExposeUrl(String, expose::Refused),
    /// The `expose` section's `port` is the provider's own port.
    ExposePort(u16),
    /// The exposing port could not be bound.
    ExposeBind(io::Error),
    /// The listener stopped on its own.
    Serve(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Runtime(error) => write!(f, "the runtime could not be built: {error}"),
            Error::Config(error) => write!(f, "the configuration could not be used: {error}"),
            Error::Lock(error) => write!(f, "the root could not be locked: {error}"),
            Error::Identities(error) => write!(f, "the identities could not be opened: {error}"),
            Error::KeySets(error) => write!(f, "the key-set cache could not be made: {error}"),
            Error::Locked { root, holder } => match holder {
                Some(holder) => write!(f, "another provider holds {}: process {holder}", root.display()),
                None => write!(f, "another provider holds {}", root.display()),
            },
            Error::Directory(path, error) => write!(f, "`{}` could not be made: {error}", path.display()),
            Error::ImageCapacity(path) => write!(f, "the Store `{}` has a capacity of 0", path.display()),
            Error::Store(error) => write!(f, "the Store could not be made ready: {error}"),
            Error::RegistryClient(error) => write!(f, "the registry client could not be made: {error}"),
            Error::Registry(error) => write!(f, "the image registry could not start: {error}"),
            Error::Deployer(error) => write!(f, "the deployer could not be made: {error}"),
            Error::Bind(error) => write!(f, "the port could not be bound: {error}"),
            Error::ExposeUrl(url, refused) => write!(f, "the expose url `{url}` {}", refused.why()),
            Error::ExposePort(port) => write!(f, "the expose port {port} is the provider's own port"),
            Error::ExposeBind(error) => write!(f, "the expose port could not be bound: {error}"),
            Error::Serve(error) => write!(f, "the listener stopped: {error}"),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Runtime(error) => Some(error),
            Error::Config(error) => Some(error),
            Error::Lock(error) => Some(error),
            Error::Identities(error) => Some(error),
            Error::KeySets(error) => Some(error),
            Error::Locked { .. } => None,
            Error::Directory(_, error) => Some(error),
            Error::ImageCapacity(_) => None,
            Error::Registry(error) => Some(error),
            Error::Store(error) => Some(error),
            Error::RegistryClient(_) => None,
            Error::Deployer(error) => Some(error),
            Error::Bind(error) => Some(error),
            Error::ExposeUrl(..) | Error::ExposePort(_) => None,
            Error::ExposeBind(error) => Some(error),
            Error::Serve(error) => Some(error),
        }
    }
}

impl From<config::Error> for Error {
    fn from(error: config::Error) -> Self {
        Error::Config(error)
    }
}
