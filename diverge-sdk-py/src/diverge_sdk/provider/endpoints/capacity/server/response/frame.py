"""What a server's response frame carries for a capacity request."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Frame", "encode", "decode"]


class Frame(Model):
    """How much the caller may still use: three counts of bytes, each the
    most of its resource the caller could use up as of the instant of
    the answer, as the provider allots it.

    One of these on channel `0`, then the scope finishes. The payload is
    this struct as JSON, with no tag.

    `container_memory` and `container_disk` are reckoned by reservation:
    against what the running containers' requests reserved, not against
    what the host has free. A member whose resource the `Capabilities` do
    not hold out carries any number, and a caller does not read it.
    There is no failure; a member this version does not know is
    ignored."""

    images_disk: int = Field(ge=0)
    """The number of BYTES the caller could still add to the Store by a
    push or a merge. Read only where `images.store` is held out."""
    container_memory: int = Field(ge=0)
    """The number of BYTES of memory a container run of the caller could
    still reserve: what remains of the provider's memory cap after every
    running container's `memory`."""
    container_disk: int = Field(ge=0)
    """The number of BYTES of overlay disk a container run of the caller
    could still reserve: what remains of the provider's container
    overlay cap after every running container's `disk`."""


def encode(frame: Frame) -> bytes:
    """The struct as JSON, and nothing in front of it."""
    return json(frame)


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the JSON."""
    return value_of(Frame, data)
