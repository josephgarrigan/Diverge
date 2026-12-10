"""Postgres: where the driver dials, and as whom.

The proxy is a database to the program beside it: three pgwire
listeners on the container's loopback, one per `Scope`, each carrying
every connection to that scope's compartment, raw, one connection one
session. No function here speaks the protocol: the program's driver
does, as it would to any Postgres, and what it needs from this package
is where (the address, or the whole URL) and as whom. The port names
the scope; the user names the role, `POSTGRES_USER` for the
compartment's owner or a name of the program's own, see `role_error`,
whose name in Postgres `role_name` computes. The proxy reads no byte of
a connection: it says which scope by the listener the socket arrived
on, in the channel request it opens, and the caller reads the user from
the driver's startup message.
"""

from __future__ import annotations

import unicodedata
from typing import TYPE_CHECKING, Literal, get_args

if TYPE_CHECKING:
    from diverge_sdk.container_proxy.inside.register.request.request import Request
    from diverge_sdk.daemon.endpoints.postgres.compartments.compartment import Compartment

__all__ = [
    "POSTGRES_INSTANCE_PORT",
    "POSTGRES_TEMPLATE_PORT",
    "POSTGRES_IMAGE_PORT",
    "POSTGRES_USER",
    "ROLE_MAX_LEN",
    "RoleError",
    "RoleErrorKind",
    "role_error",
    "role_name",
    "RoleNameError",
    "RoleNameErrorKind",
    "Scope",
    "scope_name",
    "scope_named",
    "scope_port",
    "postgres_address",
    "postgres_url",
    "postgres_url_as",
]

POSTGRES_INSTANCE_PORT = 81
"""The port of the proxy's pgwire listener for the `instance` scope,
inside the container. Each scope has a listener of its own, beside
`INSIDE_PORT`, because pgwire is not HTTP and cannot share a listener
with the paths, and because the proxy reads no byte of a connection: the
port a driver dials is the only thing that can say which scope it
means. The proxy binds it; the program's driver dials it; one copy of
the number."""

POSTGRES_TEMPLATE_PORT = 82
"""The port of the proxy's pgwire listener for the `template` scope.
See `POSTGRES_INSTANCE_PORT`."""

POSTGRES_IMAGE_PORT = 83
"""The port of the proxy's pgwire listener for the `image` scope. See
`POSTGRES_INSTANCE_PORT`."""

POSTGRES_USER = "admin"
"""The user that connects as the compartment's owner: the role that owns
the database, every schema and every object in it, and decides with
`GRANT`, `REVOKE` and row security what every other role of the
compartment may do. Not a credential: the caller's side is the
authority on what the connection may reach."""

ROLE_MAX_LEN = 36
"""The longest role name, in bytes: what Postgres's 63 leaves once the
compartment's own name and the `_` before the role's are taken."""

RoleErrorKind = Literal["empty", "long", "character"]
"""Which way a user is no role of a compartment."""

_DEBUG_ESCAPES = {"\0": "\\0", "\t": "\\t", "\r": "\\r", "\n": "\\n", "'": "\\'", "\\": "\\\\"}
"""The characters Rust's `{:?}` of a `char` escapes by name."""


def _debug_char(character: str) -> str:
    r"""A character as Rust's `{:?}` writes a `char`: in single quotes,
    with `\0`, `\t`, `\r`, `\n`, `\'` and `\\` escaped, and any other
    control character as `\u{...}`."""
    escaped = _DEBUG_ESCAPES.get(character)
    if escaped is not None:
        return f"'{escaped}'"
    if unicodedata.category(character) == "Cc":
        return f"'\\u{{{ord(character):x}}}'"
    return f"'{character}'"


class RoleError(ValueError):
    """Why a user is no role of a compartment: no name at all; more than
    `ROLE_MAX_LEN` bytes, with how many; or a character other than
    `a`-`z`, `0`-`9` and `_`, with it."""

    kind: RoleErrorKind
    """Which."""
    len: int | None
    """How many bytes, for `long`."""
    character: str | None
    """The character, for `character`."""

    def __init__(self, kind: RoleErrorKind, detail: int | str | None = None) -> None:
        len_ = detail if isinstance(detail, int) else None
        character = detail if isinstance(detail, str) else None
        super().__init__(
            "a role name is empty"
            if kind == "empty"
            else f"a role name is {len_} bytes, more than {ROLE_MAX_LEN}"
            if kind == "long"
            else f"a role name holds {_debug_char(character or '')}, and holds only `a` to `z`, `0` to `9` and `_`"
        )
        self.kind = kind
        self.len = len_
        self.character = character


_ROLE_CHARACTERS = frozenset("abcdefghijklmnopqrstuvwxyz0123456789_")
"""What a role name holds: `a`-`z`, `0`-`9` and `_`."""


def role_error(role: str) -> RoleError | None:
    """Whether a user names a role of a compartment, and why not: the
    `RoleError`, or `None` when it does. The rules, which the caller
    checks before it makes or dials anything:

    1. **One to `ROLE_MAX_LEN` bytes**, of its UTF-8.
    2. **Only `a`-`z`, `0`-`9` and `_`.** Lowercase, so that a name
       written unquoted in the program's SQL (`GRANT ... TO name`) is the
       name, Postgres folding nothing.
    3. **`POSTGRES_USER` is the compartment's owner.** Any other is a
       role of the compartment's own, made by its first connection with
       nothing but the right to connect: what it may do is the owner's to
       grant. Its name in Postgres is the compartment's, `_`, and the
       name: see `role_name`.

    The first offending character is the one reported."""
    if not role:
        return RoleError("empty")
    length = len(role.encode("utf-8", "surrogatepass"))
    if length > ROLE_MAX_LEN:
        return RoleError("long", length)
    for character in role:
        if character not in _ROLE_CHARACTERS:
            return RoleError("character", character)
    return None


def role_name(registered: Request, scope: Scope, role: str) -> str:
    """A role's name in Postgres, for the program's SQL (a `GRANT`'s `TO`,
    a row security policy's), computed from what the container was
    registered with, as the daemon computes it: `registered`, the
    registration the program was handed; `scope`, which of its three
    compartments; and `role`, as a connection's user names it.
    `POSTGRES_USER` is the compartment's owner, whose name is the
    compartment's (`compartments.Compartment`'s `name()`); any other is
    that name, `_`, and the role's. Both are `[a-z0-9_]`, so the name is
    written in SQL as it is, unquoted.

    The compartment is the one the daemon reaches for the scope: by the
    registration's `template`, its `index` or `owner`, its `kind`, and its
    image's digest. Raises the `RoleNameError` for what has no name."""
    error = role_error(role)
    if error is not None:
        raise RoleNameError("role", error) from error
    owner = _compartment_of(registered, scope).name()
    return owner if role == POSTGRES_USER else f"{owner}_{role}"


def _compartment_of(registered: Request, scope: Scope) -> Compartment:
    """The compartment the daemon reaches for `scope` of the container
    `registered` names, or the `RoleNameError` `no_instance`."""
    # Imported here: the compartment's module imports `Scope` from this
    # one, and the registration's imports the compartment's `Kind`.
    from diverge_sdk.container_proxy.inside.register.request.request import RequestIndex
    from diverge_sdk.daemon.endpoints.postgres import container
    from diverge_sdk.daemon.endpoints.postgres.compartments import compartment
    from diverge_sdk.daemon.key.owner import AgentVariant as KeyOwnerAgent
    from diverge_sdk.daemon.reference.agent import AgentTemplateIndex
    from diverge_sdk.daemon.reference.dependency import Dependency
    from diverge_sdk.daemon.reference.owner import AgentVariant as OwnerAgent
    from diverge_sdk.daemon.reference.tool import ToolTemplateIndex

    template = registered.template
    if scope == "instance":
        if isinstance(registered, RequestIndex):
            index = registered.index
            if registered.kind == "agent":
                return compartment.Instance(
                    instance=container.AgentVariant(agent=AgentTemplateIndex(template=template, index=index))
                )
            return compartment.Instance(instance=container.ToolVariant(tool=ToolTemplateIndex(template=template, index=index)))
        if not isinstance(registered.owner, KeyOwnerAgent):
            raise RoleNameError("no_instance")
        agent = registered.owner.agent
        return compartment.Instance(
            instance=container.DependencyVariant(
                dependency=Dependency(
                    template=template,
                    owner=OwnerAgent(agent=AgentTemplateIndex(template=agent.template, index=agent.index)),
                )
            )
        )
    if scope == "template":
        return compartment.TemplateVariant(template=compartment.Template(kind=registered.kind, template=template))
    return compartment.ImageVariant(image=compartment.Image(digest=registered.image.digest))


RoleNameErrorKind = Literal["role", "no_instance"]
"""Which way `role_name` has no name."""


class RoleNameError(ValueError):
    """Why `role_name` has no name: `role`, the role is no role (see
    `role_error`; the `RoleError` is its `role` and its cause); or
    `no_instance`, the `instance` scope of a dependency tool whose owner
    is `template`, which runs for no one agent and has no `instance`."""

    kind: RoleNameErrorKind
    """Which."""
    role: RoleError | None
    """Why the role is no role, for `role`."""

    def __init__(self, kind: RoleNameErrorKind, role: RoleError | None = None) -> None:
        super().__init__(
            str(role) if role is not None else "a dependency tool whose owner is `template` has no `instance` scope"
        )
        self.kind = kind
        self.role = role


Scope = Literal["instance", "template", "image"]
"""Which of its three compartments a container's connection reaches: the
listener the driver dials (`scope_port`). Snake case in JSON:
`"instance"`, `"template"`, `"image"`. The rules, which are the caller's
to keep:

1. **`instance` is the container's own.** An agent's, a standalone
   tool's, or a dependency tool's for the one agent it runs for. Nothing
   else reaches it.
2. **`template` is every container's made from the same template.** An
   agent template's, a tool template's, or a dependency template's across
   every agent that declares it.
3. **`image` is every container's of the same image**, by digest.
4. **A dependency tool whose image's `scope` is `template` has no
   `instance`.** It runs for no one agent, and a connection that names
   `instance` is refused, as a database that does not exist is.
5. **No other name is a scope.** A connection that names anything else
   is refused the same way.

One connection reaches one of them; a program may hold any number of
connections to each."""


def scope_name(scope: Scope) -> str:
    """The scope's name: `instance`, `template` or `image`. The Rust's
    `Scope::name`."""
    return scope


def scope_port(scope: Scope) -> int:
    """The port of the scope's listener on the container's loopback:
    `POSTGRES_INSTANCE_PORT`, `POSTGRES_TEMPLATE_PORT` or
    `POSTGRES_IMAGE_PORT`. The Rust's `Scope::port`."""
    if scope == "instance":
        return POSTGRES_INSTANCE_PORT
    if scope == "template":
        return POSTGRES_TEMPLATE_PORT
    return POSTGRES_IMAGE_PORT


def scope_named(name: str) -> Scope | None:
    """The scope a name is, or `None` for a name that is none of the
    three: rule 5. The Rust's `Scope::named`."""
    for scope in get_args(Scope):
        if scope == name:
            return scope
    return None


def postgres_address(scope: Scope) -> tuple[str, int]:
    """Where to point the driver for one of the container's scopes: the
    proxy's pgwire listener for it on the container's loopback,
    `("127.0.0.1", scope_port(scope))`, the host and port every socket
    API takes.

    Every connection the driver opens here is one session with that
    scope's compartment (the port is what chooses it, see `Scope`; the
    proxy reads no byte of the connection) opened as the driver asks and
    held until either side hangs up; a pool is the ordinary case. The
    proxy passes everything through unread, TLS negotiation included. A
    session that ended is a hang-up the driver already knows how to
    report, and the proxy retries nothing: a socket cannot be resumed,
    and a pool reconnects on its own."""
    return ("127.0.0.1", scope_port(scope))


def postgres_url(scope: Scope) -> str:
    """The whole URL of one of the container's scopes as its owner, for a
    driver that takes one: `postgres://admin@127.0.0.1:81?sslmode=disable`.
    See `postgres_url_as`."""
    return postgres_url_as(scope, POSTGRES_USER)


def postgres_url_as(scope: Scope, role: str) -> str:
    """The whole URL of one of the container's scopes as a role:
    `postgres://reader@127.0.0.1:82?sslmode=disable`.

    The user is the role (`POSTGRES_USER` for the owner, or a name
    `role_error` passes) with no password: a container has no credential
    of its own to offer. The port is the `Scope`'s (`scope_port`), which
    is what chooses it, and there is no path: the port names the scope,
    and a driver that wants a database name sends one that nothing reads.
    TLS is off, because the proxy is loopback and the conduit beyond it is
    the provider's to secure; a driver that negotiated TLS here would be
    negotiating with whatever the caller routed the bytes to."""
    return f"postgres://{role}@127.0.0.1:{scope_port(scope)}?sslmode=disable"
