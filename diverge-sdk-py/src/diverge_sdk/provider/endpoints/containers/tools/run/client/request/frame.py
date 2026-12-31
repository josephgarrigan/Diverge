"""What a client's request frame carries for a tool container run."""

from __future__ import annotations

from typing import TypeAlias

from diverge_sdk.shared.containers.request.container import CONTAINER, Container
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]

Frame: TypeAlias = Container
"""Ask a provider to create a tool container.

A `Container` and nothing else: the image, the limits, the arguments. What makes
it a tool container rather than the other kind is not in the request: it is the
image, and it is what the caller does on the channels once it runs, the five MCP
exchanges in `shared.mcp`, into
the server the container runs."""

TAG = 1
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `provider.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the container as JSON, matching `images.read`
    rather than the postcard the image Store's requests use: one of these is
    sent per container, and the arguments are a JSON value, which cannot come
    back out of postcard at all."""
    return tagged(TAG, json(frame, CONTAINER))


def decode(data: bytes) -> Frame:
    """The request out of its payload: an empty one, a tag naming some
    other request, or a body that does not parse is the `DecodeError`."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return value_of(CONTAINER, rest)
