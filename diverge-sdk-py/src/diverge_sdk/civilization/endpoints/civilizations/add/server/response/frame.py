"""What a server's response frame carries for a civilizations add."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Added", "Exists", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class Added(Strict):
    """The record is kept, by this ID. Tag `0`."""

    added: CivilizationId


class Exists(Strict):
    """A record of this ID — the same remote, as the same account — is
    kept already; nothing changed, its address among it. Tag `1`."""

    exists: CivilizationId


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure; nothing changed. Tag `3`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Added | Exists | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A civilizations add's answer: added, a record of that ID already,
unauthorized, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which, in the order of the variants, and the rest is that
variant's own JSON: the record's `CivilizationId`, a base62 string, for
the first two; the error for the last; nothing for `Unauthorized`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"added":"..."}`, `{"exists":"..."}`,
`{"error":...}` - and a bare variant the string alone -
`"unauthorized"`. The wire is the tag byte and the payload, never this.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_CIVILIZATION_ID: TypeAdapter[CivilizationId] = TypeAdapter(CivilizationId)

ADDED = 0
EXISTS = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Added):
        return tagged(ADDED, json(frame.added, _CIVILIZATION_ID))
    if isinstance(frame, Exists):
        return tagged(EXISTS, json(frame.exists, _CIVILIZATION_ID))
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
    if tag == ADDED:
        return Added(added=parse(_CIVILIZATION_ID, rest))
    if tag == EXISTS:
        return Exists(exists=parse(_CIVILIZATION_ID, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
