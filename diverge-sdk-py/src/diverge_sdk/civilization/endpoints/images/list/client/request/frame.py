"""What a client's request frame carries for a list."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import is_none
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .filter import Filter

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Filter):
    """Ask the civilization for the images in its Stores, narrowed.

    Everything is optional, and a request with none of it — `{}` on the
    wire — is every image the caller's grants reach, on every provider.
    The members but `count` and `relay` together are the filter. The
    civilization applies the filter, provider by provider, and sends each image
    it lets through as an `Image`. The count caps what comes back."""

    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many images to send at most, counting what comes back and not what
    the filter reads; once that many have been sent the scope finishes,
    whether or not more would have matched. `0` sends nothing and finishes
    at once. Absent, no cap."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 159
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
