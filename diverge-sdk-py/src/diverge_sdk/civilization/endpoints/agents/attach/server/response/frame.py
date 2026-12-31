"""What a server's response frame carries for an attach."""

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
    "ATTACHED",
    "NOT_FOUND",
    "TEMPLATE_NOT_FOUND",
    "IN_TEMPLATE",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "encode",
    "decode",
]

ATTACHED = 0
NOT_FOUND = 1
TEMPLATE_NOT_FOUND = 2
IN_TEMPLATE = 7
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 4


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. The agent was not given the tool, and never saw it. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["attached", "not_found", "template_not_found", "in_template", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""An attach's answer: the agent has the tool, no agent is the one
named, no template is, the agent's own template lists the tool, or a
failure.

It is one question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which: `0` for `Attached`, `1` for
`NotFound`, `2` for
`TemplateNotFound`, `7` for
`InTemplate`, `3` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `4` for
`Error`. Only the error carries anything after it.

# Answers, and one failure

`NotFound`, `TemplateNotFound` and `InTemplate` are ANSWERS: the
civilization looked, and the agent or the template is none it has, or
the agent has the tool by its own template, for as long as the agent
is, and nothing is retried.
An `Error` is the absence of an answer: the civilization
could not make the change, for whatever reason it knows.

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
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"attached": ATTACHED, "not_found": NOT_FOUND, "template_not_found": TEMPLATE_NOT_FOUND, "in_template": IN_TEMPLATE, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ATTACHED:
        return "attached"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == TEMPLATE_NOT_FOUND:
        return "template_not_found"
    if tag == IN_TEMPLATE:
        return "in_template"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
