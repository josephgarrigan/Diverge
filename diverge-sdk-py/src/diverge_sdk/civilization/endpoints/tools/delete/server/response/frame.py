"""What a server's response frame carries for a delete."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict, is_empty
from diverge_sdk.civilization import key
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.identity import Identity
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "InUse",
    "InUseVariant",
    "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant",
    "DELETED",
    "NOT_FOUND",
    "IN_USE",
    "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE",
    "ERROR",
    "encode",
    "decode",
]

DELETED = 0
NOT_FOUND = 1
IN_USE = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 4


class InUse(Model):
    """What follows the `in_use` tag, as JSON:
    `{"agents":[...],"accounts":[...],"agent_templates":[...],"tool_templates":[...]}`,
    each list absent when empty."""

    agents: list[key.Agent] = Field(default_factory=list[key.Agent], exclude_if=is_empty)
    """The agents that have it, in the order they came to."""
    accounts: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """The accounts that name it their authorizer. See
    `authorizer.Named`, whose members these three are."""
    agent_templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The agent templates that name it theirs, by id."""
    tool_templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tool templates that name it theirs, by id."""


class InUseVariant(Strict):
    """The agents here have the tool, by their declaring it or their
    records listing it, and the accounts and templates here name it their
    authorizer: at least one of either. Nothing changed. Tag `2`."""

    in_use: InUse


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. The tool is as it was. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "unauthorized"] | InUseVariant | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A delete's answer: the tool is deleted, no tool is the one named,
something has it or names it, or a failure.

It is one question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which: `0` for `Deleted`, `1` for
`NotFound`, `2` for `InUse`, `3` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `4` for
`Error`. Only `InUse` and the error carry
anything after it.

# Answers, and one failure

`NotFound` and `InUse` are ANSWERS:
the civilization looked, and no tool of the caller's is the one
named, or what is named has it or names it its authorizer, and
nothing is retried: the caller has the wrong tool, or asks again once
all of them have let it go.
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
    if isinstance(frame, InUseVariant):
        return tagged(IN_USE, json(frame.in_use))
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == IN_USE:
        return InUseVariant(in_use=parse(InUse, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
