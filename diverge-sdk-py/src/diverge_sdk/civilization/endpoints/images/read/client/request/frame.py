"""What a client's request frame carries for the civilization's read scope."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.platform import Some
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Open a read scope on the civilization: the question whether it can supply
    the ONE image this request names, and, where it can, a scope to ask on
    channels for that image's manifests, blobs, proof and DIVERGE.md. See
    `read` for whom the civilization asks."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    image: Image
    """The image: see `Image`. The digest is the image; the references are
    where a provider may fetch it from."""
    platforms: Some | None = Field(default=None, exclude_if=is_none)
    """The platforms wanted of the image: one or more, each once, each a
    platform string such as `linux/amd64`. The civilization looks until it has
    found a source for every one, and reports no platform that is not
    among them. Absent, any platform will do: the first source that can
    supply anything of the image ends the looking."""
    ignore: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """The remote civilizations the civilization does not ask, by the identities they
    answer as. A civilization asking another sends every identity it was itself
    told to ignore, and its own. Absent, none."""


TAG = 145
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
