"""What a server's response frame carries for an agents delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.authorizer.named import Named
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "DELETED",
    "NOT_FOUND",
    "ACTIVE",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "InUse",
    "IN_USE",
    "encode",
    "decode",
]

DELETED = 0
NOT_FOUND = 1
ACTIVE = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 7
ERROR = 4
IN_USE = 6


class InUse(Strict):
    """A tool that would go with the agent is the authorizer of what is
    named here, which would stay, and nothing was deleted. A tool template
    that is the agent's alone is never named: it goes with the agent. Tag
    `6`."""

    in_use: Named


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. See `shared.error.Error` for why it says so little. Tag
    `4`."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "active", "unauthorized"] | InUse | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A delete's answer: the agent is deleted, no agent is the one named,
the agent is active, a tool it owns is an authorizer, or a failure.

A delete is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Deleted`, `1` for
`NotFound`, `2` for `Active`, `3` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `7` for
`UnauthorizedWithMessage`, `6` for
`InUse`, `4` for
`Error` - and only the errors and `InUse` carry
anything after it.

# Four answers, one failure

`NotFound` and `Active` are
ANSWERS: the civilization looked, and either no agent of the caller's
is the one named, or one does and a loop is running in it, and in
either case nothing was deleted and nothing is retried - the
caller has the wrong name, or waits for the loop to end and asks
again. `InUse` is one too: what is named lets the
tool go first. An `Error` is the absence of an answer: the
civilization could not delete the agent, for whatever reason it knows,
and the agent is as it was.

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


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, InUse):
        return tagged(IN_USE, json(frame.in_use))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "active": ACTIVE, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ACTIVE:
        return "active"
    if tag == IN_USE:
        return InUse(in_use=parse(Named, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
