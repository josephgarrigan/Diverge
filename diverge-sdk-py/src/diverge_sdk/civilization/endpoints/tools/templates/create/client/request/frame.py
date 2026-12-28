"""What a client's request frame carries for a create."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import is_none
from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Template):
    """Ask the civilization to make a template.

    The template and nothing else: there is no name to choose, since the
    template's id is its hash. The civilization answers the id whether the
    template is new or was made before (by a create, or by an agent's
    program declaring it at its registration), so a caller that creates
    the same template twice holds one."""

    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 25
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON, as every request of the
    civilization's is."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
