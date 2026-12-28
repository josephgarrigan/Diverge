"""What a client's request frame carries for events list."""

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
    """Ask the civilization for the events, narrowed.

    Everything is optional, and a request with none of it - `{}` on the
    wire - is every event, when the account holds `list` over events.
    The members but `count` together are the filter. The civilization
    applies the filter and sends each event it lets through as an
    `Event`, in id order,
    and keeps sending as events are added and their counts raised. The
    count keeps the initial listing to the latest that many; what
    follows it has no cap."""

    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many events the initial listing is kept to, counting what
    matches and not what the filter reads: the LATEST that many by
    id are the listing. What comes after the word that the list is
    whole is every event added or changed, with no cap - the window
    bounds what was there when the scope opened, not what comes in;
    an event the window left out whose count is raised after
    arrives as added, since the client has not seen it. `0` is a
    listing of nothing, told whole at once, and watched. Absent, no
    cap: every event that matches."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 109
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
