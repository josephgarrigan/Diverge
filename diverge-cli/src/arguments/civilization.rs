//! What `diverge civilization` takes.

use std::num::{NonZeroU32, NonZeroU64};

use clap::Subcommand;

use super::Lifecycle;

/// The civilization on this host: started, stopped, or one setting of it
/// — its port, its idle seconds,
/// its administrators, its identity, its Postgres, its connections
/// — read or written
/// by itself. The settings are not worked on whole: there is no
/// `civilization config`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Civilization {
    /// Start or stop the civilization: see [`lifecycle`](crate::lifecycle).
    #[command(flatten)]
    Lifecycle(Lifecycle),
    /// Read or write the TCP port the civilization accepts the protocol on.
    #[command(subcommand)]
    Port(Port),
    /// Read or write how many seconds a container lies unused before
    /// the civilization ends its run.
    #[command(name = "idle_seconds", subcommand)]
    IdleSeconds(IdleSeconds),
    /// Read or write whether the civilization uses the identities signed in
    /// on this host, besides those its database keeps.
    #[command(name = "filesystem_identities", subcommand)]
    FilesystemIdentities(FilesystemIdentities),
    /// List the civilization's administrators, add one, or delete one.
    #[command(subcommand)]
    Admins(Admins),
    /// Read or write who the civilization is.
    #[command(subcommand)]
    Identity(Identity),
    /// Read or write which database the civilization runs on.
    #[command(subcommand)]
    Postgres(Postgres),
    /// Read or write how many connections the civilization keeps to one
    /// peer — a provider, or another civilization — and how much one of
    /// them carries before it counts as full. The civilization reads
    /// these at its start.
    #[command(subcommand)]
    Connections(Connections),
}

/// The settings of the civilization's `connections`, each a command beneath
/// `diverge civilization connections`, named as the section names it: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Connections {
    /// Read or write the fewest connections the civilization keeps open to
    /// one peer, `connections.min`.
    #[command(subcommand)]
    Min(Count),
    /// Read or write the most connections the civilization opens to one
    /// peer, `connections.max`. One written less than `min` means
    /// `min`: that many connections, and never another number.
    #[command(subcommand)]
    Max(Count),
    /// Read or write how many frames one connection takes in, in a
    /// second, before it counts as full, `connections.frames_in`.
    #[command(name = "frames_in", subcommand)]
    FramesIn(PerSecond),
    /// Read or write how many frames one connection sends out, in a
    /// second, before it counts as full, `connections.frames_out`.
    #[command(name = "frames_out", subcommand)]
    FramesOut(PerSecond),
    /// Read or write how many bytes one connection takes in, in a
    /// second, before it counts as full, `connections.bytes_in`.
    #[command(name = "bytes_in", subcommand)]
    BytesIn(PerSecond),
    /// Read or write how many bytes one connection sends out, in a
    /// second, before it counts as full, `connections.bytes_out`.
    #[command(name = "bytes_out", subcommand)]
    BytesOut(PerSecond),
}

/// What is done to a number of connections, the civilization's
/// `connections.min` or `connections.max`: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Count {
    /// Print the number, as the civilization reads it: the default where
    /// none was set, and for `max` never less than `min`.
    Get,
    /// Write the number. Refused while the civilization is running on the
    /// root: stop the civilization first.
    Set {
        /// The number of connections: `1` or more.
        #[arg(value_name = "COUNT")]
        value: NonZeroU32,
    },
}

/// What is done to one of the civilization's four targets for a
/// connection, each a number for one second: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum PerSecond {
    /// Print the number, as the civilization reads it: the default where
    /// none was set.
    Get,
    /// Write the number. Refused while the civilization is running on the
    /// root: stop the civilization first.
    Set {
        /// How many in one second: a plain integer, `1` or more.
        /// `125000` bytes is one megabit a second.
        #[arg(value_name = "PER_SECOND")]
        value: NonZeroU64,
    },
}

/// What is done to the civilization's `postgres`: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Postgres {
    /// Print which database, on one line:
    /// `{"kind":"local","max_connections":8192}`, or
    /// `{"kind":"remote","url":"…","has_password":true}`. The
    /// password is never printed.
    Get,
    /// Write which database, whole: the kind, and what that kind
    /// takes. Refused while the civilization is running on the root: stop
    /// the civilization first.
    #[command(subcommand)]
    Set(PostgresKind),
}

/// The kind of database a `postgres set` writes: each kind is its own
/// command, with that kind's settings as its flags, so that a setting
/// of one kind cannot be given to the other.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum PostgresKind {
    /// A Postgres the civilization runs itself, under the root.
    Local {
        /// The most connections the cluster accepts at once. Absent,
        /// the default, 8192 — not what was set before.
        #[arg(long, value_name = "COUNT")]
        max_connections: Option<u32>,
    },
    /// A Postgres the civilization dials.
    Remote {
        /// Where to dial and as whom, as a Postgres URL with no
        /// password: `postgres://user@host:port/database`.
        #[arg(long)]
        url: String,
        /// The password. Absent, the civilization dials with none — not
        /// with the one set before.
        #[arg(long)]
        password: Option<String>,
    },
}

/// What is done to a program's `identity`, the civilization's or the
/// provider's: see [`setting`](crate::cli::setting).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Identity {
    /// Print the identity, on one line: `{"issuer":"…","subject":"…"}`,
    /// or `null` where none is set.
    Get,
    /// Write the identity, whole: both its issuer and its subject.
    /// Refused while the program is running on the root: stop it
    /// first. There is no setting it to none.
    Set {
        /// The identity's issuer, exactly as its discovery document
        /// names it.
        #[arg(long)]
        issuer: String,
        /// The identity's subject: the `sub` of its tokens.
        #[arg(long)]
        subject: String,
    },
}

/// What is done to the civilization's `admins`: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Admins {
    /// Print the administrators, one line each, in the order they
    /// were added: `{"index":0,"issuer":"…","subject":"…"}`. The index is
    /// what `delete` takes.
    Get,
    /// Add an administrator, after the last. Refused while the civilization
    /// is running on the root: stop the civilization first. Refused where
    /// the identity is an administrator already.
    Add {
        /// The identity's issuer, exactly as its discovery document
        /// names it.
        #[arg(long)]
        issuer: String,
        /// The identity's subject: the `sub` of its tokens.
        #[arg(long)]
        subject: String,
    },
    /// Delete the administrator at an index. Refused while the civilization
    /// is running on the root: stop the civilization first. Every
    /// administrator after it moves one index down.
    Delete {
        /// The administrator's index, as `get` prints it: `0` is the
        /// first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}

/// What is done to a program's `port`, the civilization's or the
/// provider's: see [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Port {
    /// Print the port, as the program reads it: the default where
    /// none was set.
    Get,
    /// Write the port. Refused while the program is running on the
    /// root: stop it first.
    Set {
        /// The port.
        #[arg(value_name = "PORT")]
        value: u16,
    },
}

/// What is done to the civilization's `filesystem_identities`: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum FilesystemIdentities {
    /// Print `true` or `false`, as the civilization reads it: the default
    /// where none was set.
    Get,
    /// Write `true` or `false`. Refused while the civilization is running on
    /// the root: stop the civilization first.
    Set {
        /// Whether the civilization uses them.
        #[arg(value_name = "BOOL", action = clap::ArgAction::Set)]
        value: bool,
    },
}

/// What is done to the civilization's `idle_seconds`: see
/// [`setting`](crate::cli::setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum IdleSeconds {
    /// Print the number of seconds, as the civilization reads it: the
    /// default where none was set.
    Get,
    /// Write the number of seconds. Refused while the civilization is
    /// running on the root: stop the civilization first.
    Set {
        /// The number of seconds.
        #[arg(value_name = "SECONDS")]
        value: u64,
    },
}
