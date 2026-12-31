"""What a server's response frame carries for a rename."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "RENAMED",
    "NOT_FOUND",
    "IN_USE",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "encode",
    "decode",
]

RENAMED = 0
NOT_FOUND = 1
IN_USE = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 4


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. The agent is named as it was. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["renamed", "not_found", "in_use", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A rename's answer: the agent is named as asked, no agent is the
one named, the name is another's, or a failure.

It is one question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which: `0` for `Renamed`, `1` for
`NotFound`, `2` for `InUse`, `3` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `4` for
`Error`. Only the error carries anything after it.

# Answers, and one failure

`NotFound` and `InUse` are ANSWERS:
the civilization looked, and no agent of the caller's is the one
named, or another has the name, and nothing is retried.
An `Error` is the absence of an answer: the civilization
could not make the change, for whatever reason it knows.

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
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"renamed": RENAMED, "not_found": NOT_FOUND, "in_use": IN_USE, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == RENAMED:
        return "renamed"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == IN_USE:
        return "in_use"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
