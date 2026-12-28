"""What a client's request frame carries for a list."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import is_none
from diverge_sdk.shared.relay import Relay

from .filter import Filter
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Filter):
    """Ask the civilization for the caller's tools, narrowed. Everything
    but `arguments` is optional, and a request with nothing else,
    `{"arguments":false}` on the wire, is every tool of the caller's, each
    template without its arguments. The members but `arguments`, `count`
    and `relay` are the `Filter`, flattened in. The civilization applies the
    filter, oldest made first, sends each tool it lets through as a
    `Listed`, and keeps sending as the tools, the agents that have them
    and what runs change. The count keeps the list to the first that many
    that match."""

    arguments: bool
    """Whether the list carries each template's arguments. Required, `True`
    or `False`, and never supposed, so `{}` is no request. `True`, every
    template the list sends has its `arguments`, and the caller's
    `arguments` grants reach every tool the list shows: where they do not
    reach one of them the list is answered `forbidden`, and nothing is
    sent. `False`, no template the list sends has them, and nothing
    beyond the `list` is asked."""
    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many tools the list is kept to, counting what matches and not
    what the filter reads: the first that many that match are the list,
    and one leaving that window is removed as one entering it is added.
    `0` is a list of nothing, told whole at once. Absent, no cap."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 89
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON: the filter's members, each absent
    when it says nothing, then the rest."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
