"""One provider, as the civilization holds it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.civilization.endpoints.providers.status import Status
from diverge_sdk.shared.identity import Identity

from diverge_sdk.civilization.endpoints.providers import direction
from diverge_sdk.provider.endpoints.capacity.server.response.frame import Frame as Capacity

__all__ = ["Provider", "PROVIDER", "Incoming", "Outgoing", "key"]


class _Head(Model):
    """The members before the direction."""

    identity: Identity
    """The provider's identity: the `(issuer, subject)` its token establishes
    in the handshake."""


class _Tail(Model):
    """The members after the direction."""

    enabled: bool
    """Whether the civilization works with it: dials it, or admits it."""
    description: str
    """What it is, in the caller's words — the operator's note, which the
    provider never sees; empty where none was given."""
    tags: list[str]
    """The tags on it, sorted."""
    created: UtcDateTime
    """When the record was made."""
    creator: Creator
    """Who made it."""
    status: Status
    """Where the civilization stands with it now: see `Status`."""
    capacity: Capacity | None = Field(default=None, exclude_if=is_none)
    """The provider's latest answer to the civilization's `capacity` ask, as the
    civilization cached it: see `provider.endpoints.capacity.server.response.Frame`. Absent until the provider has answered
    once, and whenever the status is not `connected`."""


class Incoming(_Tail, direction.Incoming, _Head):
    """A provider that dials the civilization: the record with `direction`
    `incoming` and its `ips`."""


class Outgoing(_Tail, direction.Outgoing, _Head):
    """A provider the civilization dials: the record with `direction`
    `outgoing` and its `address`."""


Provider = Annotated[Incoming | Outgoing, Field(discriminator="direction")]
"""One provider the civilization keeps a record of: its identity, the direction
its connection is made in — its members beside the record's own, under
`direction` — whether it is enabled, what it is in the caller's words
and its tags, who made the record and when, and where the civilization
stands with it now — and, connected, what the provider answered its
`info` and `capacity` asks.

The Rust's `direction` member is flattened (see `Direction`): its tag
and members lie after `identity`, so a provider is one class per
direction, each the record's own members and the direction's, in the
Rust's order."""

PROVIDER: TypeAdapter[Incoming | Outgoing] = TypeAdapter(Provider)


def key(provider: Incoming | Outgoing) -> Identity:
    """Keyed by the identity: see `shared.listing.Keyed`."""
    return provider.identity
