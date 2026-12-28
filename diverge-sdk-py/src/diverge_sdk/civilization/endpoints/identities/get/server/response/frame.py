"""What a server's response frame carries for identities get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.civilization.endpoints.identities.list.server.response.identity import Identity
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Found", "ErrorVariant", "FOUND", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class Found(Strict):
    """The identity, as the list reports it. Tag `0`."""

    found: Identity


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for
    why it says so little."""

    error: shared_error.Error


Frame = Found | Literal["not_found", "forbidden"] | ErrorVariant
"""A get's answer: the identity, no identity of the civilization's is the one
named, forbidden, or a failure.

A get is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads
with one byte saying which - `0` for `Found`, `1` for
`NotFound`, `2` for
`Forbidden`, `3` for `Error` - and
the rest is that variant's own JSON: one
`Identity`
for the first, as a list reports it; nothing for the second and the
third; the error for the fourth.

# One answer, one failure

`NotFound` is an ANSWER: the civilization looked, and no
identity of the civilization's is the one named, and nothing is retried. An
`Error` is the absence of an answer: the civilization could
not look, for whatever reason it knows.

# Forbidden

`Forbidden` is an answer every endpoint has: the
account the request is served for - the connection's - or the tool
the request came from holds no grant allowing
what the request asks over what it names, and nothing changed. Where
the answer is a stream it comes as an error does: exactly one, with
nothing before it, then the finish. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_FOUND: TypeAdapter[Identity] = TypeAdapter(Identity)

FOUND = 0
"""Tag for `found`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found, _FOUND))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(_FOUND, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
