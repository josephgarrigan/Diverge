"""What a server's response frame carries for logs size."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.civilization.endpoints.logs.subject import Subject
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "BytesVariant", "NotFound", "NotFoundVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "BYTES", "NOT_FOUND", "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE", "ERROR", "encode", "decode"]


class BytesVariant(Strict):
    """How many bytes, of all the logs asked of together. Tag `0`, then the
    number."""

    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class NotFound(Model):
    """What follows the `not_found` tag, as JSON: `{"of":[...]}`."""

    of: list[Subject]
    """Those that are none, as they were named: at least one."""


class NotFoundVariant(Strict):
    """Some of those named are none the civilization has. Tag `1`."""

    not_found: NotFound


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more.
    Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See
    `shared.error.Error` for why it
    says so little."""

    error: shared_error.Error


Frame = BytesVariant | NotFoundVariant | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A size's answer: the bytes, some of those named are none,
unauthorized, or a failure.

A size is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Bytes`, `1` for
`NotFound`, `2` for
`Unauthorized`, `4` for
`UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for
`Error` - and only `Unauthorized` carries nothing after it.

# Answers, and one failure

`NotFound` is an ANSWER: the civilization looked, and it has
none of those it names; no size is given of the others. An
`Error` is the absence of an answer: the civilization could
not tell, for whatever reason it knows.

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
snake case, over its payload - `{"bytes":...}`, `{"error":...}` - and
a bare variant the string alone - `"unauthorized"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)



BYTES = 0
"""Tag for `bytes`."""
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
    if isinstance(frame, BytesVariant):
        return tagged(BYTES, json(frame.bytes))
    if isinstance(frame, NotFoundVariant):
        return tagged(NOT_FOUND, json(frame.not_found))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == BYTES:
        return BytesVariant(bytes=parse(int, rest))
    if tag == NOT_FOUND:
        return NotFoundVariant(not_found=parse(NotFound, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
