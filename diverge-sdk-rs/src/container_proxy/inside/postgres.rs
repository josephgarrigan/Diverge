//! Postgres: where the driver dials.
//!
//! The proxy is a database to the program beside it — three pgwire
//! listeners on the container's loopback, one per [`Scope`], each
//! carrying every connection to that scope's compartment, raw, one
//! connection one session. No method here speaks the protocol: the
//! program's driver does, as it would to any Postgres, and what it
//! needs from this crate is where — the address, or the whole URL —
//! and as whom. The port names the scope; the user names the role,
//! [`POSTGRES_USER`] for the compartment's owner or a name of the
//! program's own, see [`role_error`], whose name in Postgres
//! [`role_name`] computes. The proxy reads no byte of a
//! connection: it says which scope by the listener the socket
//! arrived on, in the channel request it opens — see
//! [`Connect`](crate::shared::containers::postgres::request::Connect) —
//! and the caller reads the user from the driver's startup message.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use serde::{Deserialize, Serialize};

use crate::container_proxy::inside::Client;
use crate::container_proxy::inside::register::request::Request;
use crate::daemon::endpoints::postgres::Container;
use crate::daemon::endpoints::postgres::compartments::{Compartment, Kind};
use crate::daemon::key::Owner;
use crate::daemon::reference;
use crate::shared::containers::request::Which;

/// The port of the proxy's pgwire listener for the container's
/// `instance` scope, inside the container: its own, beside
/// [`INSIDE_PORT`](crate::container_proxy::inside::INSIDE_PORT),
/// because pgwire is not HTTP and cannot share a listener with the
/// paths. The proxy binds it; the program's driver dials it; one copy
/// of the number.
pub const POSTGRES_INSTANCE_PORT: u16 = 81;

/// The port of the listener for the `template` scope.
pub const POSTGRES_TEMPLATE_PORT: u16 = 82;

/// The port of the listener for the `image` scope.
pub const POSTGRES_IMAGE_PORT: u16 = 83;

/// The user that connects as the compartment's owner: the role that
/// owns the database, every schema and every object in it, and
/// decides with `GRANT`, `REVOKE` and row security what every other
/// role of the compartment may do. Not a credential: the caller's
/// side is the authority on what the connection may reach.
pub const POSTGRES_USER: &str = "admin";

/// The longest role name, in bytes: what Postgres's 63 leaves once the
/// compartment's own name and the `_` before the role's are taken.
pub const ROLE_MAX_LEN: usize = 36;

/// Why a user is no role of a compartment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoleError {
    /// No name at all.
    Empty,
    /// More than [`ROLE_MAX_LEN`] bytes, carrying how many.
    Long(usize),
    /// A character other than `a`–`z`, `0`–`9` and `_`, carrying it.
    Character(char),
}

impl std::fmt::Display for RoleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RoleError::Empty => f.write_str("a role name is empty"),
            RoleError::Long(len) => write!(f, "a role name is {len} bytes, more than {ROLE_MAX_LEN}"),
            RoleError::Character(character) => write!(
                f,
                "a role name holds {character:?}, and holds only `a` to `z`, `0` to `9` and `_`"
            ),
        }
    }
}

impl std::error::Error for RoleError {}

/// Whether a user names a role of a compartment, and why not. The
/// rules, which the caller checks before it makes or dials anything:
///
/// 1. **One to [`ROLE_MAX_LEN`] bytes.**
/// 2. **Only `a`–`z`, `0`–`9` and `_`.** Lowercase, so that a name
///    written unquoted in the program's SQL — `GRANT … TO name` — is
///    the name, Postgres folding nothing.
/// 3. **[`POSTGRES_USER`] is the compartment's owner.** Any other is a
///    role of the compartment's own, made by its first connection with
///    nothing but the right to connect: what it may do is the owner's
///    to grant. Its name in Postgres is the compartment's, `_`, and the
///    name: see [`role_name`].
pub fn role_error(role: &str) -> Option<RoleError> {
    if role.is_empty() {
        return Some(RoleError::Empty);
    }
    if role.len() > ROLE_MAX_LEN {
        return Some(RoleError::Long(role.len()));
    }
    role.chars()
        .find(|character| !matches!(character, 'a'..='z' | '0'..='9' | '_'))
        .map(RoleError::Character)
}

/// A role's name in Postgres, for the program's SQL — a `GRANT`'s
/// `TO`, a row security policy's — computed from what the container
/// was registered with, as the daemon computes it: `registered`, the
/// registration the program was handed; `scope`, which of its three
/// compartments; and `role`, as a connection's user names it.
/// [`POSTGRES_USER`] is the compartment's owner, whose name is the
/// compartment's [name](Compartment::name); any other is that name,
/// `_`, and the role's. Both are `[a-z0-9_]`, so the name is written
/// in SQL as it is, unquoted.
///
/// The compartment is the one the daemon reaches for the scope: by
/// the registration's `template`, its `index` or `owner`, its
/// `kind`, and its image's digest. See [`RoleNameError`] for what has
/// no name.
pub fn role_name(registered: &Request, scope: Scope, role: &str) -> Result<String, RoleNameError> {
    if let Some(error) = role_error(role) {
        return Err(RoleNameError::Role(error));
    }
    let template = registered.template.clone();
    let compartment = match scope {
        Scope::Instance => Compartment::Instance(match &registered.which {
            Which::Index(index) if registered.kind == Kind::Agent => {
                Container::Agent(reference::Agent::TemplateIndex { template, index: *index })
            }
            Which::Index(index) => Container::Tool(reference::Tool::TemplateIndex { template, index: *index }),
            Which::Owner(Owner::Agent(agent)) => Container::Dependency(reference::Dependency {
                template,
                owner: reference::Owner::Agent(reference::Agent::TemplateIndex {
                    template: agent.template.clone(),
                    index: agent.index,
                }),
            }),
            Which::Owner(Owner::Template) => return Err(RoleNameError::NoInstance),
        }),
        Scope::Template => Compartment::Template { kind: registered.kind, template },
        Scope::Image => Compartment::Image { digest: registered.image.digest.clone() },
    };
    let owner = compartment.name();
    Ok(if role == POSTGRES_USER { owner } else { format!("{owner}_{role}") })
}

/// Why [`role_name`] has no name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoleNameError {
    /// The role is no role: see [`role_error`].
    Role(RoleError),
    /// The `instance` scope of a dependency tool whose owner is
    /// `template`: it runs for no one agent, and has no `instance`.
    NoInstance,
}

impl std::fmt::Display for RoleNameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RoleNameError::Role(error) => error.fmt(f),
            RoleNameError::NoInstance => f.write_str(
                "a dependency tool whose owner is `template` has no `instance` scope",
            ),
        }
    }
}

impl std::error::Error for RoleNameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RoleNameError::Role(error) => Some(error),
            RoleNameError::NoInstance => None,
        }
    }
}

/// Which of its three compartments a container's connection reaches:
/// the listener the driver dials, see [`port`](Self::port). Snake case
/// in JSON: `"instance"`, `"template"`, `"image"`. The rules, which
/// are the caller's to keep:
///
/// 1. **`instance` is the container's own.** An agent's, a standalone
///    tool's, or a dependency tool's for the one agent it runs for.
///    Nothing else reaches it.
/// 2. **`template` is every container's made from the same
///    template.** An agent template's, a tool template's, or a
///    dependency template's across every agent that declares it.
/// 3. **`image` is every container's of the same image**, by digest.
/// 4. **A dependency tool whose image's `scope` is `template` has no
///    `instance`.** It runs for no one agent, and a connection to the
///    `instance` port is refused, as a database that does not exist
///    is.
///
/// One connection reaches one of them; a program may hold any number
/// of connections to each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "PostgresScope")]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// The container's own: rule 1.
    Instance,
    /// Its template's: rule 2.
    Template,
    /// Its image's: rule 3.
    Image,
}

impl Scope {
    /// Every scope, in the order of their bytes and their ports.
    pub const ALL: [Scope; 3] = [Scope::Instance, Scope::Template, Scope::Image];

    /// The scope's name: `instance`, `template` or `image`.
    pub const fn name(self) -> &'static str {
        match self {
            Scope::Instance => "instance",
            Scope::Template => "template",
            Scope::Image => "image",
        }
    }

    /// The port of the scope's listener on the container's
    /// loopback: `81`, `82` or `83`.
    pub const fn port(self) -> u16 {
        match self {
            Scope::Instance => POSTGRES_INSTANCE_PORT,
            Scope::Template => POSTGRES_TEMPLATE_PORT,
            Scope::Image => POSTGRES_IMAGE_PORT,
        }
    }

    /// The scope a name is, or `None` for a name that is none of
    /// the three.
    pub fn named(name: &str) -> Option<Scope> {
        match name {
            "instance" => Some(Scope::Instance),
            "template" => Some(Scope::Template),
            "image" => Some(Scope::Image),
            _ => None,
        }
    }
}

impl Client {
    /// Where to point the driver for one of the container's scopes:
    /// the proxy's pgwire listener for it on the container's loopback.
    ///
    /// Every connection the driver opens here is one session with that
    /// scope's compartment, see [`Scope`], opened as the driver asks and held
    /// until either side hangs up; a pool is the ordinary case. The
    /// proxy passes everything through unread, TLS negotiation
    /// included. A session that ended is a hang-up the driver already
    /// knows how to report, and the proxy retries nothing: a socket
    /// cannot be resumed, and a pool reconnects on its own.
    pub fn postgres_address(&self, scope: Scope) -> SocketAddr {
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, scope.port()))
    }

    /// The whole URL of one of the container's scopes as its owner,
    /// for a driver that takes one:
    /// `postgres://admin@127.0.0.1:81?sslmode=disable`. See
    /// [`postgres_url_as`](Self::postgres_url_as).
    pub fn postgres_url(&self, scope: Scope) -> String {
        self.postgres_url_as(scope, POSTGRES_USER)
    }

    /// The whole URL of one of the container's scopes as a role:
    /// `postgres://reader@127.0.0.1:82?sslmode=disable`.
    ///
    /// The user is the role — [`POSTGRES_USER`] for the owner, or a
    /// name [`role_error`] passes — with no password: a container has
    /// no credential of its own to offer. The port is the
    /// [`Scope`]'s, which is what chooses it, and there is no path:
    /// the port names the scope, and a driver that wants a database
    /// name sends one that nothing reads. TLS is off, because the proxy
    /// is loopback and the conduit beyond it is the provider's to
    /// secure; a driver that negotiated TLS here would be negotiating
    /// with whatever the caller routed the bytes to.
    pub fn postgres_url_as(&self, scope: Scope, role: &str) -> String {
        format!("postgres://{role}@127.0.0.1:{}?sslmode=disable", scope.port())
    }
}
