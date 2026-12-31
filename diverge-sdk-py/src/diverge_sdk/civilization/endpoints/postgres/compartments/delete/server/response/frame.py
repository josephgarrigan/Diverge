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
    through; nothing changed. The error says why. Tag `6`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `5`.

    Nothing changed. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["deleted"] | Literal["not_found"] | Literal["not_deletable"] | Literal["in_use"] | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A delete's answer: the compartment is gone, none is the one named,
it is not deletable, it is in use, unauthorized, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which - `0` for `Deleted`, `1` for
`NotFound`, `2` for
`NotDeletable`, `3` for `InUse`,
`4` for `Unauthorized`, `6` for
`UnauthorizedWithError`, `7` for
`UnauthorizedWithMessage`, `5` for
`Error` - and only the error carries anything after it.

`NotFound`, `NotDeletable`
and `InUse` are ANSWERS: the civilization looked, nothing
changed and nothing is retried. An `Error` is the
absence of an answer, and the compartment is as it was.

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

DELETED = 0
NOT_FOUND = 1
NOT_DELETABLE = 2
IN_USE = 3
UNAUTHORIZED = 4
UNAUTHORIZED_WITH_ERROR = 6
UNAUTHORIZED_WITH_MESSAGE = 7
ERROR = 5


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
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "not_deletable":
        return tagged(NOT_DELETABLE)
    if frame == "in_use":
        return tagged(IN_USE)
    return tagged(UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == NOT_DELETABLE:
        return "not_deletable"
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
