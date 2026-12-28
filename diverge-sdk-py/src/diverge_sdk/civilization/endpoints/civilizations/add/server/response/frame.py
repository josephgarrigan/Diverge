"""What a server's response frame carries for a civilizations add."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Added", "Exists", "ErrorVariant", "encode", "decode"]


class Added(Strict):
    """The record is kept, by this ID. Tag `0`."""

    added: CivilizationId


class Exists(Strict):
    """A record of this ID — the same remote, as the same account — is
    kept already; nothing changed, its address among it. Tag `1`."""

    exists: CivilizationId


class ErrorVariant(Strict):
    """A failure; nothing changed. Tag `3`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Added | Exists | Literal["forbidden"] | ErrorVariant
"""A civilizations add's answer: added, a record of that ID already, forbidden,
or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which, in the order of the variants, and the rest is that
variant's own JSON: the record's `CivilizationId`, a base62 string, for the
first two; the error for the last; nothing for `Forbidden`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"added":"…"}`, `{"exists":"…"}`,
`{"error":…}` — and a bare variant the string alone — `"forbidden"`.
The wire is the tag byte and the payload, never this.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. See `grant`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_CIVILIZATION_ID: TypeAdapter[CivilizationId] = TypeAdapter(CivilizationId)

ADDED = 0
EXISTS = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Added):
        return tagged(ADDED, json(frame.added, _CIVILIZATION_ID))
    if isinstance(frame, Exists):
        return tagged(EXISTS, json(frame.exists, _CIVILIZATION_ID))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ADDED:
        return Added(added=parse(_CIVILIZATION_ID, rest))
    if tag == EXISTS:
        return Exists(exists=parse(_CIVILIZATION_ID, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
