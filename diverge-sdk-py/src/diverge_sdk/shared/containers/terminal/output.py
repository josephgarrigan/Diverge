"""What comes out of a terminal."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.decode import DecodeError, content, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Owned",
    "Stdout",
    "Exited",
    "Signaled",
    "ErrorVariant",
    "STDOUT",
    "EXITED",
    "SIGNALED",
    "ERROR",
    "encode",
    "decode",
]

STDOUT = 0
"""Tag of `Stdout`."""
EXITED = 1
"""Tag of `Exited`."""
SIGNALED = 2
"""Tag of `Signaled`."""
ERROR = 3
"""Tag of `ErrorVariant`."""

_I32: TypeAdapter[int] = TypeAdapter(Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF, strict=True)])
I32 = Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF)]


class Stdout(Strict):
    """Tag `0`: one read of the terminal, stdout and stderr together."""

    stdout: Base64


class Exited(Strict):
    """Tag `1`: the shell exited, with this code. Last."""

    exited: I32


class Signaled(Strict):
    """Tag `2`: a signal ended it, this one. Last."""

    signaled: I32


class ErrorVariant(Strict):
    """Tag `3`: no shell started, and why. The only frame."""

    error: shared_error.Error


Frame = Stdout | Exited | Signaled | ErrorVariant
"""One frame of a terminal's output: one byte of tag, then the bytes as
they are for `Stdout`, JSON for the rest (see `terminal`)."""

FRAME: TypeAdapter[Stdout | Exited | Signaled | ErrorVariant] = TypeAdapter(Frame)

Owned = Frame
"""A `Frame` that owns its bytes: in this package every frame does."""


def encode(frame: Stdout | Exited | Signaled | ErrorVariant) -> bytes:
    """The frame's payload: its tag, then the bytes or the JSON."""
    if isinstance(frame, Stdout):
        return tagged(STDOUT, frame.stdout)
    if isinstance(frame, Exited):
        return tagged(EXITED, json(frame.exited))
    if isinstance(frame, Signaled):
        return tagged(SIGNALED, json(frame.signaled))
    return tagged(ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Stdout | Exited | Signaled | ErrorVariant:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == STDOUT:
        return Stdout(stdout=content(rest))
    if tag == EXITED:
        return Exited(exited=value_of(_I32, rest))
    if tag == SIGNALED:
        return Signaled(signaled=value_of(_I32, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
