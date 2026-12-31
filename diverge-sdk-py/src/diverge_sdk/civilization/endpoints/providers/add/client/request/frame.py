"""What a client's request frame carries for a providers add."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization.endpoints.providers import direction
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Incoming", "Outgoing", "TAG", "encode", "decode"]


class _Head(Model):
    """The members before the direction."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    identity: Identity
    """The provider, by the identity its token establishes."""


class _Tail(Model):
    """The members after the direction."""

    enabled: bool | None = Field(default=None, exclude_if=is_none)
    """Whether the civilization works with it from now on. Absent, `true`."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What it is, in the caller's words: the operator's note, which the
    provider never sees. Absent, none."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tags to put on it. Absent, none."""


class Incoming(_Tail, direction.Incoming, _Head):
    """A providers add of a provider that dials the civilization: the frame with
    `direction` `incoming` and its `ips`, beside the frame's own."""


class Outgoing(_Tail, direction.Outgoing, _Head):
    """A providers add of a provider the civilization dials: the frame with
    `direction` `outgoing` and its `address`, beside the frame's own."""


Frame = Annotated[Incoming | Outgoing, Field(discriminator="direction")]
"""Ask the civilization to keep a provider's record, and to work with it from
now on: dial it when it is outgoing, admit it when it is incoming.

The Rust's `direction` member is flattened (see `Direction`): its tag
and members lie after `identity`, so the frame is one class per
direction, each the frame's own members and the direction's, in the
Rust's order."""

FRAME: TypeAdapter[Incoming | Outgoing] = TypeAdapter(Frame)


TAG = 136
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Incoming | Outgoing) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Incoming | Outgoing:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(FRAME, rest)
