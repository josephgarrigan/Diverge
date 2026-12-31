"""What a client's request frame carries for an upload."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "File", "Directory", "TAG", "encode", "decode"]


class File(Model):
    """One file. The civilization opens one content channel for it."""

    kind: Literal["file"] = "file"
    """The tag: `"file"`."""
    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization, as one of the accounts this civilization holds
    on it: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """The agent: by its name, or by its template and its index. See
    `reference.Agent`."""
    path: list[str]
    """The file's destination, as components from the container's root;
    at least one, each a name: not empty, not `.` or `..`, holding no
    `/` and no NUL. Replaced whole, every parent made."""


class Directory(Model):
    """One directory of files. The civilization opens one content channel per
    path, and each file lands at the destination joined with its
    path."""

    kind: Literal["directory"] = "directory"
    """The tag: `"directory"`."""
    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization, as one of the accounts this civilization holds
    on it: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """The agent: by its name, or by its template and its index. See
    `reference.Agent`."""
    path: list[str]
    """The directory's destination, as components from the container's
    root; empty, the root itself. Each a name, as a file's."""
    files: list[str]
    """The paths of its files, from the directory's root, `/`-separated,
    no component empty, `.` or `..`, no path twice, and at least one."""


Frame = Annotated[File | Directory, Field(discriminator="kind")]
"""Ask the civilization to put files into an agent's container: one file at a
path, or a directory of files at a path. JSON-tagged by `kind`, snake
case: `"file"` or `"directory"`."""

FRAME: TypeAdapter[File | Directory] = TypeAdapter(Frame)


TAG = 60
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON, as every request of the civilization's
    is."""
    return tagged(TAG, json(frame, FRAME))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(FRAME, rest)
