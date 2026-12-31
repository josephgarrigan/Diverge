"""What a client's request frame carries for an expose run."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Expose one path. One JSON object behind the tag, of exactly one
    member, the `path`: `{"path":"chat"}`. Every request to the exposure
    is forwarded to the connector, on the scope. See `run`."""

    path: str
    """The exposure's path: the last part of its URL, one `path.valid`
    states."""


TAG = 31
"""This frame's tag among the scope-opening requests. See the table in
`provider.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return value_of(Frame, rest)
