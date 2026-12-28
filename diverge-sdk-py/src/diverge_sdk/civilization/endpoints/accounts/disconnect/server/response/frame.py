"""What a server's response frame carries for accounts disconnect."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
"""How many: a `u64`."""

__all__ = ["Frame", "FRAME", "Disconnected", "ErrorVariant", "DISCONNECTED", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class Disconnected(Strict):
    """Every connection a client had as it was told to close: how many,
    which is `0` where none was open. Tag `0`."""

    disconnected: U64


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for why
    it says so little."""

    error: shared_error.Error


Frame = Disconnected | Literal["not_found", "forbidden"] | ErrorVariant
"""A disconnect's answer: how many connections were closed, no account
is the one named, forbidden, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Disconnected`, `1` for
`NotFound`, `2` for `Forbidden`,
`3` for `Error` - and `Disconnected` and the error
carry JSON after it.

# Forbidden

`Forbidden` is an answer every endpoint has: the
account the request is served for - the connection's - or the tool
the request came from holds no grant allowing what the request asks
over what it names, and nothing changed. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"disconnected":1}`, `{"error":...}` -
and a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_DISCONNECTED: TypeAdapter[U64] = TypeAdapter(U64)

DISCONNECTED = 0
"""Tag for `disconnected`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Disconnected):
        return tagged(DISCONNECTED, json(frame.disconnected, _DISCONNECTED))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DISCONNECTED:
        return Disconnected(disconnected=parse(_DISCONNECTED, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
