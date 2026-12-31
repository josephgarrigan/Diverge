"""What a server's response frame carries for a delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `7`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `8`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure, in the civilization's words or the provider's. Tag `6`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["deleted"] | Literal["in_use"] | Literal["platform_not_held"] | Literal["not_found"] | Literal["unsupported"] | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A delete's answer: deleted, or why nothing was.

A delete is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Deleted`, `1` for
`InUse`, `2` for
`PlatformNotHeld`, `3` for
`NotFound`, `4` for
`Unsupported`, `5` for
`Unauthorized`, `7` for
`UnauthorizedWithError`, `8` for
`UnauthorizedWithMessage`, `6` for
`Error` - and the rest is the error's JSON for the last,
and nothing for the others.

# All, or nothing

After `Deleted` the image is gone, or the
platforms named of it are. After every other answer nothing was
deleted: the image and every platform the civilization held of it are as
they were.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case - `"deleted"`, `"in_use"`, `{"error":...}`. The wire is
the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELETED = 0
IN_USE = 1
PLATFORM_NOT_HELD = 2
NOT_FOUND = 3
UNSUPPORTED = 4
UNAUTHORIZED = 5
UNAUTHORIZED_WITH_ERROR = 7
UNAUTHORIZED_WITH_MESSAGE = 8
ERROR = 6


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "deleted":
        return tagged(DELETED)
    if frame == "in_use":
        return tagged(IN_USE)
    if frame == "platform_not_held":
        return tagged(PLATFORM_NOT_HELD)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "unsupported":
        return tagged(UNSUPPORTED)
    return tagged(UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == IN_USE:
        return "in_use"
    if tag == PLATFORM_NOT_HELD:
        return "platform_not_held"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
