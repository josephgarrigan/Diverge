"""What the civilization answers a frontend request with."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.shared.containers.frontend import output
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "HeadVariant",
    "Body",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "HEAD",
    "BODY",
    "NOT_FOUND",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "NO_FRONTEND",
    "ERROR",
    "encode",
    "decode",
    "from_owned",
]


class HeadVariant(Strict):
    """Tag `0`: the response's head. First, and once."""

    head: output.Head


class Body(Strict):
    """Tag `1`: a piece of the response's body. As JSON, standard
    base64."""

    body: Base64


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `6`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """Tag `5`: no answer, or the civilization failed: the container's words,
    or its own."""

    error: shared_error.Error


Frame = HeadVariant | Body | Literal["not_found", "unauthorized", "no_frontend"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""One answer: a frame of the program's answer, as
`frontend` states it -
exactly one `Head`, then any number of `Body` - or exactly one
`NotFound`, `Unauthorized`, `NoFrontend` or `Error`, and the finish; an
`Error` also ends a body broken off. As JSON, the bytes of a body
are standard base64.

# Unauthorized

`Unauthorized`, tag `3`,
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

HEAD = 0
BODY = 1
NOT_FOUND = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 6
UNAUTHORIZED_WITH_MESSAGE = 7
NO_FRONTEND = 4
ERROR = 5


def from_owned(owned: output.Owned) -> Frame:
    """The container's frame, as the civilization answers it: its `error` the
    civilization's `error`."""
    if isinstance(owned, output.HeadVariant):
        return HeadVariant(head=owned.head)
    if isinstance(owned, output.Body):
        return Body(body=owned.body)
    return ErrorVariant(error=owned.error)


def encode(frame: Frame) -> bytes:
    """A tag, then the head's JSON, the bytes as they are, the error's
    JSON, or nothing."""
    if isinstance(frame, HeadVariant):
        return tagged(HEAD, json(frame.head))
    if isinstance(frame, Body):
        return tagged(BODY, frame.body)
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    return tagged(NO_FRONTEND)


def decode(data: bytes) -> Frame:
    """One answer out of its payload: the tag, then the JSON or the bytes
    the tag promised."""
    tag, rest = split_tag(data)
    if tag == HEAD:
        return HeadVariant(head=parse(output.Head, rest))
    if tag == BODY:
        return Body(body=rest)
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == NO_FRONTEND:
        return "no_frontend"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
