"""One connection open through the database."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator

from .compartments.compartment import Compartment
from .container import Container

__all__ = [
    "Connection",
    "CONNECTION",
    "ContainerConnection",
    "ClientConnection",
    "Holder",
    "HOLDER",
    "ContainerVariant",
    "ClientVariant",
    "key",
]


class ContainerVariant(Strict):
    """A container, whose driver opened it: see `Container`."""

    container: Container


class ClientVariant(Strict):
    """Whoever opened it with a `compartments.connect`: the account, or
    the agent or tool the request came from."""

    client: Creator


Holder = Annotated[ContainerVariant | ClientVariant, Field(union_mode="left_to_right")]
"""Who holds a connection open. Externally tagged, snake case, and
flattened into its `Connection`: `"container":...` or `"client":...`,
exactly one of them."""

HOLDER: TypeAdapter[ContainerVariant | ClientVariant] = TypeAdapter(Holder)


class ContainerConnection(Model):
    """A `Connection` a container holds: its `Holder` is
    `ContainerVariant`, flattened beside the connection's own members."""

    id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The civilization's number for this connection, given when it is opened
    and never again: what tells two connections of one container apart,
    and what a listing keys by. Nothing else is read into it."""
    container: Container
    """Who holds it: the container, whose driver opened it."""
    compartment: Compartment
    """The compartment it reaches, the one the container's driver named:
    see `Compartment`."""
    opened: UtcDateTime
    """When the container opened it, by the civilization's clock. On the wire
    an RFC 3339 timestamp in UTC."""

    @property
    def holder(self) -> ContainerVariant:
        """Who holds it, as the Rust's flattened `holder` member."""
        return ContainerVariant(container=self.container)


class ClientConnection(Model):
    """A `Connection` a client holds, opened with a
    `compartments.connect`: its `Holder` is `ClientVariant`, flattened
    beside the connection's own members."""

    id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The civilization's number for this connection: see
    `ContainerConnection.id`."""
    client: Creator
    """Who holds it: the account, or the agent or tool the request came
    from."""
    compartment: Compartment
    """The compartment it reaches: see `Compartment`."""
    opened: UtcDateTime
    """When it was opened, by the civilization's clock. On the wire an RFC 3339
    timestamp in UTC."""

    @property
    def holder(self) -> ClientVariant:
        """Who holds it, as the Rust's flattened `holder` member."""
        return ClientVariant(client=self.client)


Connection = Annotated[ContainerConnection | ClientConnection, Field(union_mode="left_to_right")]
"""One connection a container holds open through the database now: the
civilization's number for it, who holds it (the `Holder`, flattened, so the
item carries `container` or `client`, one of the two), which of the
compartments the connection reaches, and when the connection was
opened. A holder of several is listed once per connection, each by its
id. A list sends them oldest opened first. The members are in the
Rust's order: `id`, the holder, `compartment`, `opened`."""

CONNECTION: TypeAdapter[ContainerConnection | ClientConnection] = TypeAdapter(Connection)


def key(connection: ContainerConnection | ClientConnection) -> int:
    """Keyed by the id: a container holding several connections is
    listed once per connection, and the id tells them apart."""
    return connection.id
