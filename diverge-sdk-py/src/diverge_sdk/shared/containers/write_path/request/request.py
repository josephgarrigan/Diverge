"""One file to write."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """Write one file into the container.

    Carries no content. This opens the exchange, names its destination
    and labels it; the provider answers by asking for the bytes on a
    channel of its own: see `write_bytes`. No offset and no length: a
    write replaces whatever is at the path, whole."""

    write_id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]
    """What this write is called, chosen by whoever asked for it. The
    provider quotes it back in the `write_bytes.request.Request` that
    asks for the content, and that is the whole of the correlation.
    Unique among the writes this client has open; reusing one after a
    write has finished is fine. Not the channel it arrived on, because
    channels are numbered per SENDER."""
    path: list[str]
    """The destination, as path components from the container's root:
    the same frame of reference a `filetree` stream uses."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON."""
    return value_of(Request, data)
