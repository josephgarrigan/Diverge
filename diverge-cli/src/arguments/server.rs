//! What `diverge provider` takes.

use clap::Subcommand;

use super::{Identity, Lifecycle, Port};

/// The provider on this host: started, stopped, or one setting of it
/// — its port,
/// its identity, whom it accepts, whom it dials, podman's settings,
/// whether it runs containers, its image Store,
/// where it serves what is exposed — read or
/// written by itself. The settings are
/// not worked on whole: there is no `provider config`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Server {
    /// Start or stop the server: see [`lifecycle`](crate::lifecycle).
    #[command(flatten)]
    Lifecycle(Lifecycle),
    /// Read or write the TCP port the provider accepts the protocol
    /// on.
    #[command(subcommand)]
    Port(Port),
    /// Read or write who the provider is.
    #[command(subcommand)]
    Identity(Identity),
    /// List the identities the provider accepts, add one, or delete
    /// one.
    #[command(subcommand)]
    Incoming(Incoming),
    /// List the peers the provider dials, add one, or delete one.
    #[command(subcommand)]
    Outgoing(Outgoing),
    /// Read or write one setting of the podman the provider uses.
    #[command(subcommand)]
    Podman(Podman),
    /// Turn the running of containers on or off, or read or write one
    /// setting of it.
    #[command(subcommand)]
    Containers(Containers),
    /// Turn the provider's image Store on or off, or read or write
    /// one setting of it.
    #[command(subcommand)]
    Images(Images),
    /// Turn the serving of exposures on or off, or read or write the
    /// URL or the port they are served at.
    #[command(subcommand)]
    Expose(Expose),
    /// Turn the provider's log on or off, or print whether it is on.
    #[command(subcommand)]
    Logging(Logging),
}

/// What is done to the provider's `logging`: see
/// [`provider`](crate::cli::provider). On, the provider writes who
/// connected, whether its handshake was taken, what it asked for and
/// when it went, a line each; off, it writes nothing. On where the
/// setting was never written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Logging {
    /// Print whether the provider keeps its log: `true` or `false`.
    Enabled,
    /// Have the provider keep its log. Refused while the provider is
    /// running on the root: stop it first.
    Enable,
    /// Have the provider keep no log. What it wrote before is left
    /// where it is. Refused while the provider is running on the
    /// root: stop it first.
    Disable,
}

/// What is done to the provider's `expose` section: see
/// [`provider`](crate::cli::provider). The section there is the
/// provider serving, to the public, the frontend or the API an
/// identity connected to it exposes: plain HTTP on `port`, reached
/// from outside at `url`. The section absent is it serving none.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Expose {
    /// Print whether the provider serves exposures: `true` or
    /// `false`.
    Enabled,
    /// Have the provider serve exposures: the section made, with its
    /// defaults, the URL `http://localhost` and the port `80`.
    /// Nothing changes where it is there already. Refused while the
    /// provider is running on the root: stop it first.
    Enable,
    /// Have the provider serve no exposures: the section removed,
    /// and its URL and port with it. Refused while the provider is
    /// running on the root: stop it first.
    Disable,
    /// Read or write the URL that reaches the port from outside,
    /// `expose.url`.
    #[command(subcommand)]
    Url(ExposeUrl),
    /// Read or write the port exposures are served on,
    /// `expose.port`.
    #[command(subcommand)]
    Port(ExposePort),
}

/// What is done to the provider's `expose.url`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ExposeUrl {
    /// Print the URL, or `null` where the section is absent.
    Get,
    /// Write the URL. Refused where the section is absent — enable
    /// it first — where the URL is not one the provider takes, and
    /// while the provider is running on the root.
    Set {
        /// The URL that reaches the port from outside: `http` or
        /// `https`, with a host, with no user, query or fragment, and
        /// with no trailing slash. The provider serves plain HTTP; what stands in front of
        /// the port, and whether that speaks TLS, is the operator's.
        #[arg(value_name = "URL")]
        value: String,
    },
}

/// What is done to the provider's `expose.port`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum ExposePort {
    /// Print the port, or `null` where the section is absent.
    Get,
    /// Write the port. Refused where the section is absent — enable
    /// it first — where it is the provider's own port, and while the
    /// provider is running on the root.
    Set {
        /// The TCP port. Not the provider's own.
        #[arg(value_name = "PORT")]
        value: u16,
    },
}

/// What is done to the provider's `images` section: see
/// [`provider`](crate::cli::provider). The section there is the
/// provider keeping a Store — the images clients push and merge on
/// it — and the section absent is it keeping none.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Images {
    /// Print whether the provider keeps a Store: `true` or `false`.
    Enabled,
    /// Have the provider keep a Store: the section made, with its
    /// defaults — a path of its own under the root, which
    /// `images path get` prints, and a capacity of 32 GiB. Nothing changes where it is there already.
    /// Refused while the provider is running on the root: stop it
    /// first.
    Enable,
    /// Have the provider keep no Store: the section removed, and its
    /// settings with it. The folder and every image in it are left as
    /// they are. Refused while the provider is running on the root.
    Disable,
    /// Read where the Store is kept, move it, or delete it,
    /// `images.path`.
    #[command(subcommand)]
    Path(ImagesPath),
    /// Read or write the most the Store may hold, `images.capacity`.
    #[command(subcommand)]
    Capacity(ImagesCapacity),
    /// Print how much of the Store is taken:
    /// `{"capacity":…,"used":…,"cached":…,"free":…}`, in BYTES, or
    /// `null` where the section is absent. `used` is what the images
    /// clients own take, which is the least `capacity set` may set;
    /// `cached` is what is kept besides, which the provider removes
    /// whenever room is needed.
    #[command(name = "capacity_used")]
    CapacityUsed,
}

/// What is done to the provider's `images.path`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ImagesPath {
    /// Print the path, resolved: absolute, a relative one taken from
    /// the root. `null` where the section is absent.
    Get,
    /// Move the Store to the path and write it. Refused where the
    /// section is absent, and while the provider is running on the
    /// root. The Store is moved whole — renamed where the two paths
    /// are on one filesystem, copied, checked and the old copy
    /// deleted where they are not — and if it cannot be, nothing is
    /// moved and the path is not written.
    Set {
        /// The path: absolute, or relative to the root. It must not
        /// be there, or be empty.
        #[arg(value_name = "PATH")]
        path: std::path::PathBuf,
        /// Write the path and move nothing: the Store is left at the
        /// old path, and the provider starts with an empty one at the
        /// new.
        #[arg(long)]
        no_transfer: bool,
    },
    /// Delete the Store's folder and EVERY IMAGE IN IT, so that the
    /// provider starts with an empty Store. Not undone. The path and
    /// the section stay as they are written. Refused while the
    /// provider is running on the root.
    Delete,
}

/// What is done to the provider's `images.capacity`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum ImagesCapacity {
    /// Print the number of bytes, or `null` where the section is
    /// absent.
    Get,
    /// Write the number of bytes. Refused where the section is
    /// absent, where it is less than what the images clients own
    /// take now — see `capacity_used` — and while the provider is
    /// running on the root.
    Set {
        /// The most the Store may hold, in BYTES.
        #[arg(value_name = "BYTES")]
        value: u64,
    },
}

/// What is done to the provider's `containers` section: see
/// [`provider`](crate::cli::provider). The section there is the
/// provider running containers, and the section absent is it running
/// none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Containers {
    /// Print whether the provider runs containers: `true` or `false`.
    Enabled,
    /// Have the provider run containers: the section made, with its
    /// defaults. Nothing changes where it is there already. Refused
    /// while the provider is running on the root: stop it first.
    Enable,
    /// Have the provider run no containers: the section removed, and
    /// its settings with it. Refused while the provider is running on
    /// the root: stop it first.
    Disable,
    /// Read or write the most every running container's disk may take
    /// together, `containers.container_overlay_disk`.
    #[command(name = "container_overlay_disk", subcommand)]
    ContainerOverlayDisk(Bytes),
    /// Read or write the most every running container's memory may
    /// take together, `containers.memory`; on macOS, also the memory
    /// the podman machine is given.
    #[command(subcommand)]
    Memory(Bytes),
    /// Read or write whether the provider says how much memory a
    /// running container is using, `containers.memory_usage`: the
    /// capability of that name, and the channel of a run.
    #[command(name = "memory_usage", subcommand)]
    MemoryUsage(Switch),
    /// Read or write whether the provider says how much of its own
    /// disk a running container is using, `containers.disk_usage`:
    /// the capability of that name, and the channel of a run.
    #[command(name = "disk_usage", subcommand)]
    DiskUsage(Switch),
}

/// What is done to a setting that is on or off, in a section that may
/// be absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Switch {
    /// Print whether it is on, `true` or `false`, or `null` where the
    /// section is absent: the feature is off, and nothing is in
    /// effect.
    Enabled,
    /// Turn it on. Refused where the section is absent — enable it
    /// first — and while the provider is running on the root.
    Enable,
    /// Turn it off. Refused where the section is absent, and while
    /// the provider is running on the root.
    Disable,
}

/// What is done to a setting that is a number of bytes, in a section
/// that may be absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Bytes {
    /// Print the number of bytes, or `null` where the section is
    /// absent: the feature is off, and no number is in effect.
    Get,
    /// Write the number of bytes. Refused where the section is absent
    /// — enable it first — and while the provider is running on the
    /// root.
    Set {
        /// The number of BYTES: a plain integer, `34359738368` for
        /// 32 GiB.
        #[arg(value_name = "BYTES")]
        value: u64,
    },
}

/// The settings of the provider's `podman` section, each a command
/// beneath `diverge provider podman`, named as the section names it.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Podman {
    /// List the registries the provider pulls from, add one, or
    /// delete one.
    #[command(subcommand)]
    Registries(Registries),
    /// Read where podman keeps its data, or move the data and write
    /// the new place.
    #[command(name = "storage_path", subcommand)]
    StoragePath(StoragePath),
    /// Read or write the most podman's image cache may hold.
    #[command(name = "image_cache_disk", subcommand)]
    ImageCacheDisk(ImageCacheDisk),
}

/// What is done to the provider's `podman.image_cache_disk`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum ImageCacheDisk {
    /// Print the number of bytes, as the provider reads it: the
    /// default, 32 GiB, where none was set.
    Get,
    /// Write the number of bytes. Refused while the provider is
    /// running on the root: stop it first.
    Set {
        /// The most the image cache may hold, in BYTES: a plain
        /// integer, `34359738368` for 32 GiB.
        #[arg(value_name = "BYTES")]
        value: u64,
    },
}

/// What is done to the provider's `podman.storage_path`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum StoragePath {
    /// Print the path, resolved: absolute, a relative one taken from
    /// the root, as the provider takes it.
    Get,
    /// Move podman's data to the path and write it. Refused while the
    /// provider is running on the root: stop it first. The data is
    /// moved whole — on macOS and Windows that is the podman machine,
    /// stopped first if it runs — by renames where the two paths are
    /// on one filesystem, and by a checked copy where they are not;
    /// if it cannot be, nothing is moved and the path is not written.
    Set {
        /// The path: absolute, or relative to the root.
        #[arg(value_name = "PATH")]
        path: std::path::PathBuf,
        /// Write the path and move nothing: podman's data is left at
        /// the old path, and the provider starts with none at the
        /// new. Refused on Windows while the old path's machine is
        /// there, beside which the provider would not start.
        #[arg(long)]
        no_transfer: bool,
    },
    /// Delete everything podman keeps at the path, so that the
    /// provider makes it all again at its next start: an empty store,
    /// or on macOS and Windows a machine made new. Refused while the
    /// provider is running on the root: stop it first. Every image
    /// kept there is gone and is not got back; the path itself stays
    /// as it is written.
    Delete,
}

/// What is done to the provider's `podman.registries`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Registries {
    /// Print the registries, one line each, in their order:
    /// `{"index":0,"host":"docker.io"}`. The index is what `delete`
    /// takes.
    Get,
    /// Add a registry, after the last. Refused while the provider is
    /// running on the root: stop it first. Refused where the host is
    /// listed already.
    Add {
        /// The registry's host, `docker.io`, `ghcr.io`,
        /// `registry.example.com:5000`: what an image reference names
        /// before its first `/`, with no scheme and no path.
        #[arg(value_name = "HOST")]
        host: String,
    },
    /// Delete the registry at an index. Refused while the provider is
    /// running on the root: stop it first. Every registry after it
    /// moves one index down.
    Delete {
        /// The registry's index, as `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}

/// What is done to the provider's `incoming`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Incoming {
    /// Print the identities the provider accepts, one line each, in
    /// the order they were added:
    /// `{"index":0,"issuer":"…","subject":"…"}`.
    /// The index is what `delete` takes.
    Get,
    /// Add an identity, after the last. Refused while the provider is
    /// running on the root: stop it first. Refused where the identity
    /// is listed already.
    Add {
        /// The identity's issuer, exactly as its discovery document
        /// names it.
        #[arg(long)]
        issuer: String,
        /// The identity's subject: the `sub` of its tokens.
        #[arg(long)]
        subject: String,
    },
    /// Delete the identity at an index. Refused while the provider is
    /// running on the root: stop it first. Every identity after it
    /// moves one index down.
    Delete {
        /// The identity's index, as `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}

/// What is done to the provider's `outgoing`: see
/// [`provider`](crate::cli::provider).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Outgoing {
    /// Print the peers the provider dials, one line each, in the
    /// order they were added:
    /// `{"index":0,"address":"…","issuer":"…","subject":"…"}`. The
    /// index is what `delete` takes.
    Get,
    /// Add a peer, after the last. Refused while the provider is
    /// running on the root: stop it first. Refused where the same
    /// identity at the same address is listed already.
    Add {
        /// Where the peer listens: `host:port`, dialled as
        /// `ws://<address>/`, or a URL with its own scheme.
        #[arg(long)]
        address: String,
        /// The issuer of the identity that must answer there, exactly
        /// as its discovery document names it.
        #[arg(long)]
        issuer: String,
        /// The subject of the identity that must answer there: the
        /// `sub` of its tokens.
        #[arg(long)]
        subject: String,
    },
    /// Delete the peer at an index. Refused while the provider is
    /// running on the root: stop it first. Every peer after it moves
    /// one index down.
    Delete {
        /// The peer's index, as `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}
