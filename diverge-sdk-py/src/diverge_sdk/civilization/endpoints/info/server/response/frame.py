"""What a server's response frame carries for an info request."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .info import Info

__all__ = ["Frame", "FRAME", "InfoVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class InfoVariant(Strict):
    """What the civilization is: see `Info`. Tag `0`."""

    info: Info


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `3`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `4`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `2`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = InfoVariant | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""An info's answer: what the civilization is, unauthorized, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which - `0` for `Info`, `1` for
`Unauthorized`, `3` for
`UnauthorizedWithError`, `4` for
`UnauthorizedWithMessage`, `2` for
`Error` - and the rest is that variant's own JSON: the
`Info` for the first, nothing for the bare answer, the error for the
last.

# Only a relay refuses or fails

Served here, the answer is always `Info`: the civilization
always knows what it is. `Unauthorized` and
`Error` are the relay's - a relay the account may not
use, or one that failed - as for every relayed request.

# Unauthorized

`Unauthorized`, tag `1`,
`UnauthorizedWithMessage`, tag `4`
and then the message, and
`UnauthorizedWithError`, tag `3`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"info":{"version":"1.1.2"}}`,
`{"error":...}` - and a bare variant the string alone -
`"unauthorized"`. The wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

INFO = 0
UNAUTHORIZED = 1
UNAUTHORIZED_WITH_ERROR = 3
UNAUTHORIZED_WITH_MESSAGE = 4
ERROR = 2


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, InfoVariant):
        return tagged(INFO, json(frame.info))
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
    if tag == INFO:
        return InfoVariant(info=parse(Info, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
