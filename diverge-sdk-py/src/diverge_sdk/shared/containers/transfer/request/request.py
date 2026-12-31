"""What to move, and where."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """Copy one file out of this container into another.

    Opened on the scope of the container the file is IN. The other
    container is named by its id, and the client must be running it:
    see `transfer` for the rule. No `write_id`, unlike a write: nothing
    is asked of the client, so there is nothing to correlate. No offset
    and no length: the file is copied whole, and the destination is
    replaced whole."""

    path: list[str]
    """The file, as path components from this container's root: the same
    meaning of "path" a `read` carries."""
    id: str
    """The container the file is written into, by the id its run
    answered: the `response.Id`."""
    destination: list[str]
    """The destination, as path components from THAT container's root,
    replaced whole, as a write replaces it."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON."""
    return value_of(Request, data)
