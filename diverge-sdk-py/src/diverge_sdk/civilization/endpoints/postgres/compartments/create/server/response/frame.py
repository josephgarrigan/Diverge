"""What a server's response frame carries for a create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `4`.

    Nothing was made. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["created"] | Literal["exists"] | Literal["not_found"] | Literal["forbidden"] | ErrorVariant
"""A create's answer: the compartment is made, it was there already, what
it would be of is not there, forbidden, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which — `0` for `Created`, `1` for `Exists`, `2` for
`NotFound`, `3` for `Forbidden`, `4` for `Error` — and only the error
carries anything after it.

`Exists` and `NotFound` are ANSWERS: the civilization looked, nothing
changed and nothing is retried. An `Error` is the absence of an
answer, and nothing was made.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Nothing is retried. See `grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"error":…}` — and a bare variant the string
alone — `"created"`. The wire is the tag byte and the payload, never
this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
EXISTS = 1
NOT_FOUND = 2
FORBIDDEN = 3
ERROR = 4


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "created":
        return tagged(CREATED)
    if frame == "exists":
        return tagged(EXISTS)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return "created"
    if tag == EXISTS:
        return "exists"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
