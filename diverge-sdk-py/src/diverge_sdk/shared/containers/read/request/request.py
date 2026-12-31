"""One file to read."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """Read one file out of the container.

    No offset and no length. A read starts at the beginning and runs to
    whatever end it finds, because a file being written to has no
    stable size to address into: see `response.Frame` for what that
    costs and how it is reported."""

    path: list[str]
    """The file, as path components from the container's root: the same
    meaning of "path" as everywhere else in this API, and the same frame
    of reference a `filetree` stream uses, so a caller watching a
    container reads a file by handing back the path the watch just
    named. Components rather than a joined string: a path is a
    sequence, and joining it would invent a separator."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON."""
    return value_of(Request, data)
