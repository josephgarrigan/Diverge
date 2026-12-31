"""What a client's request frame carries for identities list."""

from __future__ import annotations

from diverge_sdk.civilization._request import RequestHead
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .filter import Filter

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Filter, RequestHead):
    """Ask the civilization for the identities signed in on its host,
    narrowed. Everything is optional, and a request with none of it - `{}`
    on the wire - is every identity."""



TAG = 126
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
