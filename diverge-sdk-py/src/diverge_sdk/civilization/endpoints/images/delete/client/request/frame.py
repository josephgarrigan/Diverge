"""What a client's request frame carries for a delete."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to delete one image in its Store on a provider, or some
    of its platforms: the provider and the digest name the image, as
    `list` answers them. See `delete` for the rules."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    provider: Identity
    """The provider whose Store of the civilization's the image is deleted from:
    see `Identity`."""
    digest: str
    """The image's manifest digest, `<algorithm>:<hex>`."""
    platforms: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The platforms to delete of it: each once, each a platform string such
    as `linux/amd64`. Absent or empty, the whole image. Every one must be
    a platform the civilization holds of the image there, or the delete is
    `platform_not_held` and nothing is deleted. Naming every platform held
    deletes the image."""


TAG = 163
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
