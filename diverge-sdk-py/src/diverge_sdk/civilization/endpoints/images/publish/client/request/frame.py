"""What a client's request frame carries for an image publish."""

from __future__ import annotations

from typing import Annotated

from pydantic import AfterValidator, Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.shared.containers.request.reference import Reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .credential import Credential
from .part import Part

__all__ = ["Frame", "TAG", "encode", "decode"]


def _parts(parts: list[Part]) -> list[Part]:
    """One image or more: an empty list does not validate."""
    if not parts:
        raise ValueError("a publish names one or more images")
    return parts


class Frame(Model):
    """Ask the civilization to publish one or more images to a registry as one
    image. See `publish` for what the civilization does with it and what the
    request is judged by."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    images: Annotated[list[Part], AfterValidator(_parts)]
    """The images, and the platforms taken of each: one or more. One that
    takes every platform its manifest names is published as it is;
    anything else is merged into one new image first. A platform two of
    them take is `platform_repeated`. A list that is empty does not parse."""
    reference: Reference
    """Where it goes: the registry, and the repository path there. See
    `Reference`. The registry is one the provider the publish is done on
    uses."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tags to put on it there, each a tag as a registry takes one: one
    to 128 of letters, digits, `_`, `.` and `-`, the first not `.` or `-`.
    Absent or empty, the image is published by its digest alone."""
    credential: Credential | None = Field(default=None, exclude_if=is_none)
    """What to write to the registry as: see `Credential`. Absent, the
    registry is asked as nobody, which a registry that takes writes from
    nobody allows."""
    provider: Identity | None = Field(default=None, exclude_if=is_none)
    """The provider to do it on: see `Identity`. Absent, the civilization picks
    one. Named, it must be one that could have been picked."""


TAG = 164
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
