"""What a client's request frame carries for an image push."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.platform import Some
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .source import Source

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to push an image into its Store on a provider: the
    provider's `images.push`, asked by the civilization as itself. See `push`
    for where the image comes from and what the request is judged by."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    provider: Identity
    """The provider to push to, and whose Store of the civilization's the image
    goes into: see `Identity`."""
    image: Image
    """The image: its digest, which is the image, and the references under
    which its bytes may be fetched. A reference naming a registry the
    provider uses lets the provider fetch it there; with none that does,
    the source is asked for it."""
    source: Source
    """Who is asked for the image where the provider asks: the client, or the
    civilization, which finds a source itself. See `Source`. Required."""
    platforms: Some
    """The platforms to hold of the image: one or more, each once, each a
    platform string such as `linux/amd64`. Required. Every one must be a
    platform the image has, or the push is `platform_not_found` and
    nothing is added. A provider holds a platform it could not run, and a
    push of a digest the civilization owns there already adds the platforms it
    lacked."""


TAG = 160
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
