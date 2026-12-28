"""What a client's request frame carries for accounts list."""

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
    """Ask the civilization for the accounts, narrowed.

    Everything is optional, and a request with none of it - `{}` on the
    wire - is every account the caller's grants reach. The members but
    `count` together are the filter. The civilization applies the filter,
    oldest first, and sends each account it lets through as an
    `Account`,
    and keeps sending as the accounts change. The count keeps the
    list to the first that many that match."""

    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many accounts the list is kept to, counting what matches
    and not what the filter reads: the first that many that match
    are the list, and one leaving that window is removed as one
    entering it is added. `0` is a list of nothing, told whole at
    once. Absent, no cap."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 47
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
