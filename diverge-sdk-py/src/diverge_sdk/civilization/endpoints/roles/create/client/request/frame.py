"""What a client's request frame carries for roles create."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization.grant.grant import Grant
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to create a role under a name. A name that is a
    role's already is refused."""

    name: str
    """The name, unique among roles; compared and not read."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What the role is for, in words of the caller's; compared by
    nobody and read by people. Absent, none."""
    grants: list[Grant] = Field(default_factory=list[Grant], exclude_if=is_empty)
    """The grants: see `Grant`. Empty, a role that allows nothing,
    which is not a failure."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 52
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
