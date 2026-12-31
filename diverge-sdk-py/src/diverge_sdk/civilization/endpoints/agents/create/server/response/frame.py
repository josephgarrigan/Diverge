"""What a server's response frame carries for a create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .created import Created

__all__ = ["Frame", "FRAME", "CreatedVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class CreatedVariant(Strict):
    """The agent exists: its template, its index, and its name if the
    request gave one. Tag `0`."""

    created: Created


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`: nothing changed. See `shared.error.Error`
    for why it says so little."""

    error: shared_error.Error


Frame = CreatedVariant | Literal["in_use", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A create's answer: the agent exists, and what names it; the name is
in use; or a failure.

A create is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Created`, `1` for
`InUse`, `2` for `Unauthorized`,
`4` for `UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for
`Error`. The rest is that variant's own JSON: the agent's
`Created` for the first, the error for the last, and nothing for the
two between.

# Answers, and one failure

`InUse` is an ANSWER: the civilization looked, and the
name is an agent's of the caller's already, and nothing was
created and nothing is retried - the caller uses the agent it has
or chooses another name. An `Error` is the absence
of an answer: the
civilization could not create the agent, for whatever reason it knows, and
nothing is held.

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
a bare variant the string alone - `"in_use"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
IN_USE = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, and that variant's own JSON: the agent, the error, or
    nothing."""
    if isinstance(frame, CreatedVariant):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "in_use":
        return tagged(IN_USE)
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    raise ValueError(f"not a frame: {frame!r}")


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then, for the agent and the
    error, its JSON."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return CreatedVariant(created=parse(Created, rest))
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
