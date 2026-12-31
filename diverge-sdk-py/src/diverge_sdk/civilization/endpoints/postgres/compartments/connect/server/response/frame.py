"""What a server's response frame carries for a connect."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "BytesVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class BytesVariant(Strict):
    """Bytes of the backend protocol, as the database said them. Tag
    `0`. As JSON, standard base64; on the wire, the bytes as they are."""

    bytes_: Base64 = Field(alias="bytes")


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure before anything was dialled. Tag `3`."""

    error: shared_error.Error


Frame = BytesVariant | Literal["not_found"] | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""One answer on a connection: bytes the database said, or the one
answer that says why there is no connection.

A payload leads with one byte saying which - `0` for
`Bytes`, `1` for `NotFound`, `2`
for `Unauthorized`, `3` for `Error`.
The rules:

1. `Bytes` comes zero or more times, in the order the database
   said them, and the finish follows the last: the session over,
   by either end. Where they are cut means nothing.
2. `NotFound`, `Unauthorized` and `Error` each come alone, with
   nothing before them, and the finish follows: no connection was
   made.
3. What fails once the connection is admitted is in the bytes, as
   Postgres's own `ErrorResponse`: see `connect`.

# Unauthorized

`Unauthorized`, tag `2`,
`UnauthorizedWithMessage`, tag `5`
and then the message, and
`UnauthorizedWithError`, tag `4`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - the bytes in base64,
`{"bytes":"..."}`, `{"error":...}` - and a bare variant the string
alone - `"not_found"`. The wire is the tag byte and the payload,
never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BYTES = 0
NOT_FOUND = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the bytes as they are, nothing, or the error's JSON."""
    if isinstance(frame, BytesVariant):
        return tagged(BYTES, frame.bytes_)
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    return tagged(UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """An answer out of its payload: the tag, then the database's bytes
    as they are, nothing for a bare answer, the error's JSON for a
    failure."""
    tag, rest = split_tag(data)
    if tag == BYTES:
        return BytesVariant(bytes=rest)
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
