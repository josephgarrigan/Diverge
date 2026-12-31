"""What a client's request frame carries for an images merge."""

from __future__ import annotations

from typing import Annotated

from pydantic import AfterValidator, Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.civilization.endpoints.images.publish.client.request.part import Part
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


def _parts(parts: list[Part]) -> list[Part]:
    """One image or more: an empty list does not validate."""
    if not parts:
        raise ValueError("a merge names one image or more")
    return parts


class Frame(Model):
    """Ask the civilization to make one image of one or more, in its Store on a
    provider. See `merge` for where the images come from and what the
    request is judged by."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    provider: Identity
    """The provider the image is made on, and whose Store of the civilization's it
    goes into: see `Identity`."""
    images: Annotated[list[Part], AfterValidator(_parts)]
    """The images, and the platforms taken of each: one or more. A platform
    two of them take is `platform_repeated`. A list that is empty does not
    parse."""


TAG = 167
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
