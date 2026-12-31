"""What a server's response frame carries for identities delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "DELETED", "NOT_FOUND", "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE", "FILESYSTEM", "OWN", "IN_USE", "ERROR", "encode", "decode"]


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `7`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `8`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    Nothing changed. See
    `shared.error.Error` for why it
    says so little."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "unauthorized", "filesystem", "own", "in_use"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A delete's answer: the identity is gone, no identity is the one
named, unauthorized, the identity is in use or is one that is not deleted
here, or a failure.

A delete is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Deleted`, `1` for
`NotFound`, `2` for
`Unauthorized`, `7` for
`UnauthorizedWithError`, `8` for
`UnauthorizedWithMessage`, `3` for
`Error`, `4` for `Filesystem`, `5`
for `Own`, `6` for `InUse` - and only the
error carries anything after it.

# Answers, and one failure

`NotFound` is an ANSWER: the civilization looked, and no
identity is the one named; nothing changed and nothing is retried. An
`Error` is the absence of an answer: the civilization could
not delete it, for whatever reason it knows.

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
"""Tag for `deleted`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
UNAUTHORIZED = 2
"""Tag for `unauthorized`."""
UNAUTHORIZED_WITH_ERROR = 7
"""Tag for `unauthorized_with_error`."""
UNAUTHORIZED_WITH_MESSAGE = 8
"""Tag for `unauthorized_with_message`."""
FILESYSTEM = 4
"""Tag for `filesystem`."""
OWN = 5
"""Tag for `own`."""
IN_USE = 6
"""Tag for `in_use`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED, "filesystem": FILESYSTEM, "own": OWN, "in_use": IN_USE}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == FILESYSTEM:
        return "filesystem"
    if tag == OWN:
        return "own"
    if tag == IN_USE:
        return "in_use"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
