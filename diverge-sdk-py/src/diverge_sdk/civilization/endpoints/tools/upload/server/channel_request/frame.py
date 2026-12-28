"""What a server's channel request frame carries for an upload."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.wire.decode import parse
from diverge_sdk.wire.encode import json

__all__ = ["Frame", "encode", "decode"]


class Frame(Model):
    """Send the content of one file: what the civilization asks the client for,
    and the only thing. The bytes travel as responses on a channel the
    civilization opened (one per file of a directory, one for a file) and the
    client answers with the file's pieces and finishes. A struct and no
    tag: one thing to ask for is a struct, and the scope says which
    upload."""

    path: str | None = Field(default=None, exclude_if=is_none)
    """Which file: its path as the request named it, for a directory;
    absent for a file, which has the one."""


def encode(frame: Frame) -> bytes:
    """JSON, and nothing in front of it: the payload is the object."""
    return json(frame)


def decode(data: bytes) -> Frame:
    """The object, parsed; a payload that is not one is the `body`
    error."""
    return parse(Frame, data)
