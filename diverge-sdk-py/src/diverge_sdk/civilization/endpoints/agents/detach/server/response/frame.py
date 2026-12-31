"""What a server's response frame carries for a detach."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Active",
    "ActiveVariant",
    "InTemplate",
    "InTemplateVariant",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "DETACHED",
    "NOT_FOUND",
    "ACTIVE",
    "IN_TEMPLATE",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "encode",
    "decode",
]

DETACHED = 0
NOT_FOUND = 1
ACTIVE = 2
IN_TEMPLATE = 7
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 4


class Active(Model):
    """What follows the `active` tag, as JSON: `{"templates":[...]}`."""

    templates: list[str]
    """The tools of those asked for that the agent is using, by their
    templates' ids: at least one."""


class ActiveVariant(Strict):
    """The agent has a tool call or a resource read unanswered in the
    tools named here; nothing changed. Tag `2`."""

    active: Active


class InTemplate(Model):
    """What follows the `in_template` tag, as JSON: `{"templates":[...]}`."""

    templates: list[str]
    """Those of the ones asked for that the agent's template lists, by id:
    at least one."""


class InTemplateVariant(Strict):
    """The agent's own template lists the tool templates named here, so
    none of those is ever taken; nothing changed. Tag `7`."""

    in_template: InTemplate


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Every tool is as it was. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["detached", "not_found", "unauthorized"] | ActiveVariant | InTemplateVariant | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A detach's answer: every tool is detached, no agent is the one named,
the agent's own template lists some of the tools, the agent is using
some of the tools, or a failure.

It is one question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which: `0` for `Detached`, `1` for
`NotFound`, `2` for `Active`, `7` for
`InTemplate`, `3` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `4` for
`Error`. Only `Active`, `InTemplate`, the message and the errors
carry anything after it.

# Answers, and one failure

`InTemplate` is an ANSWER: a tool of the agent's template is the
agent's for as long as the agent is, and the caller asks again without
it. `NotFound` and `Active` are ANSWERS too:
the civilization looked, and no agent of the caller's is the one
named, or the agent has a call or a read unanswered in a tool named,
and nothing is retried: the caller waits and asks again.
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
    if isinstance(frame, ActiveVariant):
        return tagged(ACTIVE, json(frame.active))
    if isinstance(frame, InTemplateVariant):
        return tagged(IN_TEMPLATE, json(frame.in_template))
    return tagged({"detached": DETACHED, "not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DETACHED:
        return "detached"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ACTIVE:
        return ActiveVariant(active=parse(Active, rest))
    if tag == IN_TEMPLATE:
        return InTemplateVariant(in_template=parse(InTemplate, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
