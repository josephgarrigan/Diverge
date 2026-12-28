"""What the civilization answers a terminal with."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.shared.containers.terminal import output as terminal_output
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Stdout",
    "Exited",
    "Signaled",
    "ErrorVariant",
    "STDOUT",
    "EXITED",
    "SIGNALED",
    "NOT_FOUND",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
    "from_owned",
]

_I32 = Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF)]

_STRICT_I32: TypeAdapter[int] = TypeAdapter(Annotated[int, Field(ge=-0x8000_0000, le=0x7FFF_FFFF, strict=True)])


class Stdout(Strict):
    """Tag `0`: one read of the terminal, stdout and stderr together. As
    JSON, standard base64."""

    stdout: Base64


class Exited(Strict):
    """Tag `1`: the shell exited, with this code. Last."""

    exited: _I32


class Signaled(Strict):
    """Tag `2`: a signal ended it, this one. Last."""

    signaled: _I32


class ErrorVariant(Strict):
    """Tag `5`: no shell started, or the civilization failed: the container's
    words, or its own."""

    error: shared_error.Error


Frame = Stdout | Exited | Signaled | Literal["not_found", "forbidden"] | ErrorVariant
"""One answer: a frame of the terminal's output, as
`shared.containers.terminal` states it (any number of `stdout`, then
exactly one `exited` or `signaled`) or exactly one `not_found` (tag `3`:
nothing is an agent by that reference), `forbidden` (tag `4`: the
account holds no `exec` grant reaching it) or `error`, and the finish.
As JSON, the bytes of stdout are standard base64."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

STDOUT = 0
EXITED = 1
SIGNALED = 2
NOT_FOUND = 3
FORBIDDEN = 4
ERROR = 5


def from_owned(owned: terminal_output.Owned) -> Frame:
    """The container's frame, as the civilization answers it: its `error` the
    civilization's `error`."""
    if isinstance(owned, terminal_output.Stdout):
        return Stdout(stdout=owned.stdout)
    if isinstance(owned, terminal_output.Exited):
        return Exited(exited=owned.exited)
    if isinstance(owned, terminal_output.Signaled):
        return Signaled(signaled=owned.signaled)
    return ErrorVariant(error=owned.error)


def encode(frame: Frame) -> bytes:
    """A tag, then the bytes as they are, or the JSON, or nothing."""
    if isinstance(frame, Stdout):
        return tagged(STDOUT, frame.stdout)
    if isinstance(frame, Exited):
        return tagged(EXITED, json(frame.exited))
    if isinstance(frame, Signaled):
        return tagged(SIGNALED, json(frame.signaled))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else FORBIDDEN)


def decode(data: bytes) -> Frame:
    """One answer out of its payload: the tag, then the bytes or the JSON
    the tag promised."""
    tag, rest = split_tag(data)
    if tag == STDOUT:
        return Stdout(stdout=rest)
    if tag == EXITED:
        return Exited(exited=parse(_STRICT_I32, rest))
    if tag == SIGNALED:
        return Signaled(signaled=parse(_STRICT_I32, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
