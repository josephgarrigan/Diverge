"""What a client's request frame carries for a tools get."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization for one tool: see `reference.Tool`,
    the template by id and whose it is. The request states whether the
    template's arguments are to be shown."""

    tool: reference.Tool
    """The tool: its template and its owner."""
    arguments: bool
    """Whether the answer carries the template's arguments. Required,
    `True` or `False`, and never supposed. `True`, the template in the
    answer has its `arguments`, and the caller holds the `arguments` action
    over the tool beside the `get`: one who does not is answered
    `forbidden`. `False`, the template in the answer has none, and nothing
    beyond the `get` is asked."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 90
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
