"""What one frame of a command's stream carries."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64, serialize
from diverge_sdk.wire.decode import DecodeError, content, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Owned",
    "Stdout",
    "Stderr",
    "Exited",
    "Signaled",
    "ErrorVariant",
    "STDOUT",
    "STDERR",
    "EXITED",
    "SIGNALED",
    "ERROR",
    "encode",
    "decode",
    "base64",
]

I32 = Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF)]

STDOUT = 0
"""Tag of `Stdout`."""
STDERR = 1
"""Tag of `Stderr`."""
EXITED = 2
"""Tag of `Exited`."""
SIGNALED = 3
"""Tag of `Signaled`."""
ERROR = 4
"""Tag of `ErrorVariant`."""


class Stdout(Strict):
    """Tag `0`: one read of the command's stdout. As JSON, standard
    base64."""

    stdout: Base64


class Stderr(Strict):
    """Tag `1`: one read of its stderr. As JSON, standard base64."""

    stderr: Base64


class Exited(Strict):
    """Tag `2`: it exited, with this code. Last."""

    exited: I32


class Signaled(Strict):
    """Tag `3`: a signal ended it, this one. Last."""

    signaled: I32


class ErrorVariant(Strict):
    """Tag `4`: it never ran, and why. The only frame."""

    error: shared_error.Error


Frame = Stdout | Stderr | Exited | Signaled | ErrorVariant
"""One frame of a command's stream, in the order `exec` states: one byte
of tag, then the variant's own (the bytes as they are for stdout and
stderr, JSON for the rest). Stdout and stderr per read, then exactly
one `Exited` or `Signaled`, last; or a lone `ErrorVariant` for a
command that never ran."""

FRAME: TypeAdapter[Stdout | Stderr | Exited | Signaled | ErrorVariant] = TypeAdapter(Frame)

Owned = Frame
"""A `Frame` that owns its bytes: in this package every frame does, so
the two are one type."""


def encode(frame: Stdout | Stderr | Exited | Signaled | ErrorVariant) -> bytes:
    """The frame's payload: its tag, then the bytes or the JSON."""
    if isinstance(frame, Stdout):
        return tagged(STDOUT, frame.stdout)
    if isinstance(frame, Stderr):
        return tagged(STDERR, frame.stderr)
    if isinstance(frame, Exited):
        return tagged(EXITED, json(frame.exited))
    if isinstance(frame, Signaled):
        return tagged(SIGNALED, json(frame.signaled))
    return tagged(ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Stdout | Stderr | Exited | Signaled | ErrorVariant:
    """A frame out of its payload: the tag, then the bytes or the JSON
    the tag promised."""
    tag, rest = split_tag(data)
    if tag == STDOUT:
        return Stdout(stdout=content(rest))
    if tag == STDERR:
        return Stderr(stderr=content(rest))
    if tag == EXITED:
        return Exited(exited=value_of(_I32, rest))
    if tag == SIGNALED:
        return Signaled(signaled=value_of(_I32, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)


_I32: TypeAdapter[int] = TypeAdapter(Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF, strict=True)])


def base64(data: bytes) -> str:
    """A command's bytes as JSON: standard base64, what the JSON form of
    a stdout or stderr frame carries wherever one is printed."""
    return serialize(data)
