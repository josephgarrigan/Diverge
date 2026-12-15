"""One remote daemon, as this daemon records it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.daemon._time import UtcDateTime
from diverge_sdk.daemon.creator.creator import Creator
from diverge_sdk.daemon.endpoints.providers.ip import Ip
from diverge_sdk.shared.identity import Identity

from .id import DaemonId
from .routes import Routes

__all__ = ["Daemon", "key"]


class Daemon(Model):
    """One remote daemon this daemon reaches: a record of one account of ours
    there. The rules:

    1. **The ID** is how a relay, and an agent's listing of a tool the
       remote runs, name it: the hash of
       `daemon`, `identity` and `routes` — see `DaemonId.of` — so none of
       the three ever changes. Only the description and the tags do.
    2. **The remote** is `daemon`, the identity the remote daemon answers
       a handshake as. Several records may name the same remote: each is
       another account of ours there.
    3. **Ours** is `identity`, the identity this daemon presents to it,
       one of the host's; its issuer is the remote's, the one issuer the
       handshake between the two speaks.
    4. **Reached** through any connected provider whose daemons list holds
       `daemon` by a route its `Routes` let through: the remote is
       reachable exactly while it is announced so on one of them."""

    id: DaemonId
    """The ID: what it reaches and as whom, hashed. Unique among the records."""
    description: str
    """What it is, in the caller's words; empty where none was given."""
    daemon: Identity
    """The remote daemon, by the identity it answers as."""
    identity: Identity
    """The identity this daemon presents to it: our account there."""
    providers: list[Identity] | None = Field(default=None, exclude_if=is_none)
    """The routes it may be reached by: see `Routes`. Its members lie
    beside the record's own; this and the next two are `Routes`'s, and
    `routes` reads them as one. The providers it may be reached through,
    by identity. Absent, or empty, any."""
    ips: list[Ip] | None = Field(default=None, exclude_if=is_none)
    """The IPs, or blocks, its connection to that provider may be at. Absent,
    or empty, any."""
    addresses: list[str] | None = Field(default=None, exclude_if=is_none)
    """The dial targets that provider may have dialled it at — each a
    `host:port` or a URL, as the provider's configuration writes it.
    Absent, or empty, any, a route the provider did not dial among them."""
    tags: list[str]
    """The tags on it, sorted."""
    created: UtcDateTime
    """When it was added."""
    creator: Creator
    """Who added it."""
    connected: bool
    """Whether this daemon holds a connection to it now."""

    @property
    def routes(self) -> Routes:
        """The routes it may be reached by, as one `Routes`: the three
        members the Rust flattens into the record."""
        return Routes(providers=self.providers, ips=self.ips, addresses=self.addresses)


def key(daemon: Daemon) -> DaemonId:
    """Keyed by the ID: see `shared.listing.Keyed`."""
    return daemon.id
