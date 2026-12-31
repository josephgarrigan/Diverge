"""What a server's response frame carries for identities get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.civilization.endpoints.identities.list.server.response.identity import Identity
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Found", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "FOUND", "NOT_FOUND", "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE", "ERROR", "encode", "decode"]


class Found(Strict):
    """The identity, as the list reports it. Tag `0`."""

    found: Identity


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for
    why it says so little."""

    error: shared_error.Error


Frame = Found | Literal["not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A get's answer: the identity, no identity of the civilization's is the one
named, unauthorized, or a failure.

A get is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Found`, `1` for
`NotFound`, `2` for
`Unauthorized`, `4` for
`UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for
`Error` - and the rest is that variant's own JSON: one
`Identity`
for the first, as a list reports it; nothing for the second and the
third; the error for the fourth.

# One answer, one failure

`NotFound` is an ANSWER: the civilization looked, and no
identity of the civilization's is the one named, and nothing is retried. An
`Error` is the absence of an answer: the civilization could
not look, for whatever reason it knows.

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

_FOUND: TypeAdapter[Identity] = TypeAdapter(Identity)

FOUND = 0
"""Tag for `found`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
UNAUTHORIZED = 2
"""Tag for `unauthorized`."""
UNAUTHORIZED_WITH_ERROR = 4
"""Tag for `unauthorized_with_error`."""
UNAUTHORIZED_WITH_MESSAGE = 5
"""Tag for `unauthorized_with_message`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found, _FOUND))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(_FOUND, rest))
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
