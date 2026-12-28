"""What a client's request frame carries for a tree."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.container_proxy.outside.endpoints import _tagged_json

__all__ = ["Frame", "encode", "decode"]


class Frame(Model):
    """Watch the container's tree. An empty object: there is nothing to
    say of it. `/proc`, `/sys` and `/dev` are left out of every tree, and
    everything else the container has is in it."""


_TAG = 3
"""This frame's tag among the scope-opening requests: see the table in
`outside.endpoints`."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return _tagged_json.encode(_TAG, frame)


def decode(data: bytes) -> Frame:
    """The frame out of its payload, its tag checked."""
    return _tagged_json.decode(_TAG, Frame, data)
