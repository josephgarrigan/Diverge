"""What a server's response frame carries for a templates create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Created", "Exists", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class Created(Strict):
    """The template is made, and this is its id. Tag `0`."""

    created: str


class Exists(Strict):
    """A template of the same hash was made before, and this is its id;
    nothing was made. Tag `1`."""

    exists: str


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    Nothing is held. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Created | Exists | Literal["unauthorized", "authorizer_not_found"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A create's answer: the template is made, under this id; a template
of the same hash was made before, and this is its id; or a
failure.

A create is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Created`, `1` for
`Exists`, `2` for `Unauthorized`,
`4` for `UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `5` for
`AuthorizerNotFound`, `3` for
`Error` - and the rest is that variant's own JSON: the id
as a JSON string for the first two, the error for the third.

# Exists is not a failure

`Exists` is an ANSWER: the civilization holds a template
of exactly this hash already, and it made nothing - the id
answered is the one that template has, and nothing is retried. An
`Error` is the absence of an answer: the template
could not be made, for whatever reason the civilization knows, and
nothing is held.

`AuthorizerNotFound` is an answer too, of
the template and not of the caller: see
`authorizer`.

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

CREATED = 0
"""Tag for `created`."""
EXISTS = 1
"""Tag for `exists`."""
UNAUTHORIZED = 2
"""Tag for `unauthorized`."""
UNAUTHORIZED_WITH_ERROR = 4
"""Tag for `unauthorized_with_error`."""
UNAUTHORIZED_WITH_MESSAGE = 6
"""Tag for `unauthorized_with_message`."""
ERROR = 3
"""Tag for `error`."""
AUTHORIZER_NOT_FOUND = 5
"""Tag for `authorizer_not_found`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Created):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, Exists):
        return tagged(EXISTS, json(frame.exists))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(AUTHORIZER_NOT_FOUND if frame == "authorizer_not_found" else UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return Created(created=parse(str, rest))
    if tag == EXISTS:
        return Exists(exists=parse(str, rest))
    if tag == AUTHORIZER_NOT_FOUND:
        return "authorizer_not_found"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
