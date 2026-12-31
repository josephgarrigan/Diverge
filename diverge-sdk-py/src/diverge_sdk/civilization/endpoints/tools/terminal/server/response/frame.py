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
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "STDOUT",
    "EXITED",
    "SIGNALED",
    "NOT_FOUND",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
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


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `6`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """Tag `5`: no shell started, or the civilization failed: the container's
    words, or its own."""

    error: shared_error.Error


Frame = Stdout | Exited | Signaled | Literal["not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""One answer: a frame of the terminal's output, as
`terminal` states it - any
number of `Stdout`, then exactly one `Exited` or `Signaled` - or
exactly one `NotFound`, `Unauthorized` or `Error`, and the finish. As
JSON, the bytes of stdout are standard base64.

# Unauthorized

`Unauthorized`, tag `4`,
`UnauthorizedWithMessage`, tag `7`
and then the message, and
`UnauthorizedWithError`, tag `6`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

STDOUT = 0
EXITED = 1
SIGNALED = 2
NOT_FOUND = 3
UNAUTHORIZED = 4
UNAUTHORIZED_WITH_ERROR = 6
UNAUTHORIZED_WITH_MESSAGE = 7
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
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else UNAUTHORIZED)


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
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
