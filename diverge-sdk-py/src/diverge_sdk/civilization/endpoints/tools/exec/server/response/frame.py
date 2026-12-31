"""What the civilization answers an exec with."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.shared.containers.exec import response as exec_response
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Stdout",
    "Stderr",
    "Exited",
    "Signaled",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "STDOUT",
    "STDERR",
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
    """Tag `0`: one read of the command's stdout. As JSON, standard
    base64."""

    stdout: Base64


class Stderr(Strict):
    """Tag `1`: one read of its stderr. As JSON, standard base64."""

    stderr: Base64


class Exited(Strict):
    """Tag `2`: it exited, with this code. Last."""

    exited: _I32


class Signaled(Strict):
    """Tag `3`: a signal ended it, this one. Last."""

    signaled: _I32


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `7`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `8`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """Tag `6`: the command never ran, or the civilization failed: the
    container's words, or its own."""

    error: shared_error.Error


Frame = Stdout | Stderr | Exited | Signaled | Literal["not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""One answer: a frame of the command's stream, as
`exec` states it - any number of
`Stdout` and `Stderr`, then exactly one `Exited` or `Signaled` - or
exactly one `NotFound`, `Unauthorized` or `Error`, and the finish. As
JSON, the bytes of stdout and stderr are standard base64.

# Unauthorized

`Unauthorized`, tag `5`,
`UnauthorizedWithMessage`, tag `8`
and then the message, and
`UnauthorizedWithError`, tag `7`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

STDOUT = 0
STDERR = 1
EXITED = 2
SIGNALED = 3
NOT_FOUND = 4
UNAUTHORIZED = 5
UNAUTHORIZED_WITH_ERROR = 7
UNAUTHORIZED_WITH_MESSAGE = 8
ERROR = 6


def from_owned(owned: exec_response.Owned) -> Frame:
    """The container's frame, as the civilization answers it: its `error` the
    civilization's `error`."""
    if isinstance(owned, exec_response.Stdout):
        return Stdout(stdout=owned.stdout)
    if isinstance(owned, exec_response.Stderr):
        return Stderr(stderr=owned.stderr)
    if isinstance(owned, exec_response.Exited):
        return Exited(exited=owned.exited)
    if isinstance(owned, exec_response.Signaled):
        return Signaled(signaled=owned.signaled)
    return ErrorVariant(error=owned.error)


def encode(frame: Frame) -> bytes:
    """A tag, then the bytes as they are, or the JSON, or nothing."""
    if isinstance(frame, Stdout):
        return tagged(STDOUT, frame.stdout)
    if isinstance(frame, Stderr):
        return tagged(STDERR, frame.stderr)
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
    if tag == STDERR:
        return Stderr(stderr=rest)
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
