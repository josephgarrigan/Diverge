"""What a client's request frame carries for an agents list."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import is_none
from diverge_sdk.civilization._request import RequestHead
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .filter import Filter

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Filter, RequestHead):
    """Ask the civilization for the caller's agents, narrowed.

    Everything is optional, and a request with none of it - `{}` on the
    wire - is every agent of the caller's. The members but `count`
    together are the filter. The civilization applies the filter, oldest
    created first, and sends each agent it lets through as an
    `Agent`.
    The count caps what comes back.

    # Any one of, every one of

    A member that lists candidates - `names`, `templates`, `creators` -
    matches a agent that is any one of them, or was made under any one
    of them. `all_tags` matches an agent that carries every one of them,
    and `any_tags` one that carries any one of them. An empty list is
    absent, and matches every agent."""

    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many agents the list is kept to, counting what matches and not
    what the filter reads: the first that many that match are the list,
    and one leaving that window is removed as one entering it is added.
    `0` is a list of nothing, told whole at once. Absent, no cap."""


TAG = 5
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON: the filter's members, then the
    count."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
