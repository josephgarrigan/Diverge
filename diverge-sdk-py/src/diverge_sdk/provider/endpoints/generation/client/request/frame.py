"""What a client's request frame carries for a generation request."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from ...generation import Generation

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """State the generation this connection is in. One JSON object
    behind the tag, of exactly one member, the `generation`:
    `{"generation":"1766200000000000"}`. See `generation` for what the
    provider does with it."""

    generation: Generation
    """The generation: a string of ASCII digits, as `Generation`
    states."""


TAG = 24
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `provider.endpoints` for the whole
allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON. No
    bytes at all is `empty`, a tag naming another request
    `unexpected_tag`, and JSON that is not an object with a
    `generation`, or a `generation` that is not digits, is `body`."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return value_of(Frame, rest)
