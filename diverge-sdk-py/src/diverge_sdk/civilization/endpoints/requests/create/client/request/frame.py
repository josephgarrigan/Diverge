"""What a client's request frame carries for a requests create."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .to import To

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Make a request of others, and wait for the one answer it gets. See
    `create` for what the civilization does with it and what the request is
    judged by."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    request: ContentBlocks
    """The request: its content, in order, as a chat message's is. The civilization
    reads none of it, and every party it is made of lists it as it is."""
    respondable: bool
    """Whether the request takes an answer. `True`: any party it is made of
    may answer it, and the first answer the civilization takes ends it.
    `False`: no answer to it is taken, and it stands until the
    caller takes it back or the caller's scope ends. Every create states
    it: there is no default, and a request without it is not read."""
    to: To
    """Whom it is made of: see `To`."""


TAG = 166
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
