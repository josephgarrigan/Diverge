"""How a provider's connection is made: it dials the civilization, or the
civilization dials it."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none

from .ip import Cidr, IpAddr, IpVariant

__all__ = ["Direction", "DIRECTION", "Incoming", "Outgoing"]


class Incoming(Model):
    """The provider dials the civilization."""

    direction: Literal["incoming"] = "incoming"
    ips: list[Annotated[IpVariant | Cidr, Field(discriminator="type")]] | None = Field(default=None, exclude_if=is_none)
    """The source IPs it may dial from: rule 2. Absent, any."""

    def admits(self, ip: IpAddr) -> bool:
        """Whether a connection from `ip` is admitted: rule 2."""
        return self.ips is None or any(allowed.contains(ip) for allowed in self.ips)

    def dialled(self) -> str | None:
        """An incoming provider is never dialled."""
        return None


class Outgoing(Model):
    """The civilization dials the provider."""

    direction: Literal["outgoing"] = "outgoing"
    address: str
    """Where the provider listens: `host:port`, dialled as
    `ws://<address>/`, or a URL with its own scheme."""

    def admits(self, ip: IpAddr) -> bool:
        """Never: an outgoing provider that dials the civilization is refused,
        rule 1."""
        del ip
        return False

    def dialled(self) -> str | None:
        """The address the civilization dials."""
        return self.address


Direction = Annotated[Incoming | Outgoing, Field(discriminator="direction")]
"""Which end dials, and what that end needs: exactly one of the two for
every provider. Tagged by `direction`, its members beside the record's
own. The rules:

1. **Exactly one direction.** An incoming provider is never dialled.
   An outgoing provider that dials the civilization is refused, whatever IP
   it dials from.
2. **Incoming IPs.** An incoming provider's connection is admitted only
   from a source IP one of its `ips` contains, checked against the
   socket before its token is verified. Absent, any IP; empty, none.
3. **Outgoing identity.** An outgoing provider is dialled at its
   `address`, presenting the civilization's own token (its one identity's),
   and the identity that answers must be the record's; any other is
   refused. Where the address resolves is not checked.

Each variant has the Rust's `admits` and `dialled`."""

DIRECTION: TypeAdapter[Incoming | Outgoing] = TypeAdapter(Direction)
