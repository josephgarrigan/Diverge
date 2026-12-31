"""What a server's response frame carries for a transfer."""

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
    "TRANSFERRED",
    "NOT_FOUND",
    "NO_DESTINATION",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "encode",
    "decode",
]


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `3`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `5`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Literal["transferred", "not_found", "no_destination", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A transfer's answer: it landed, no agent is the one named, no
agent or tool is the destination's, unauthorized, or a failure.

A transfer is one question and one reply, sent once everything has
landed, so there is exactly one of these per scope, before the finish
that ends it. A payload leads with one byte saying which - `0` for
`Transferred`, `1` for
`NotFound`, `2` for
`NoDestination`, `4` for
`Unauthorized`, `3` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `5` for
`Error` - and the rest is that variant's own JSON:
nothing for the first four; the error for the last.

# Answers, and one failure

`NotFound` and
`NoDestination` are ANSWERS: the civilization looked, and no
agent is the one named or nothing is at the path, or the destination
names an agent or a tool that is none, and in each case nothing
landed and nothing is retried. An `Error` is the
absence of an answer: the civilization could not copy, or could not finish
copying, for whatever reason it knows; a file is at the destination
whole or as it was, never the half between, and files that landed
before the failure stay.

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

TRANSFERRED = 0
NOT_FOUND = 1
NO_DESTINATION = 2
UNAUTHORIZED = 4
UNAUTHORIZED_WITH_ERROR = 3
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 5

_BARE: dict[str, int] = {
    "transferred": TRANSFERRED,
    "not_found": NOT_FOUND,
    "no_destination": NO_DESTINATION,
    "unauthorized": UNAUTHORIZED,
}


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == TRANSFERRED:
        return "transferred"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == NO_DESTINATION:
        return "no_destination"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
