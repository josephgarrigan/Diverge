"""What a server's response frame carries for identities list."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .identity import Identity

__all__ = ["Frame", "FRAME", "Listed", "ErrorVariant", "LISTED", "FORBIDDEN", "ERROR", "encode", "decode"]


class Listed(Strict):
    """Every identity the filter lets through and the grants reach, each
    with its tags, by issuer and then subject. Tag `0`."""

    listed: list[Identity]


class ErrorVariant(Strict):
    """A failure: the identities could not be read. Tag `2`.

    See `shared.error.Error`
    for why it says so little."""

    error: shared_error.Error


Frame = Listed | Literal["forbidden"] | ErrorVariant
"""An identities list's answer: the identities, forbidden, or a
failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which - `0` for `Listed`, `1` for
`Forbidden`, `2` for `Error` - and
the rest is that variant's own JSON: the array of `Identity` for
the first, nothing for the second, the error for the third.

# Forbidden

`Forbidden` is an answer every endpoint has: the
account the request is served for - the connection's - or the tool
the request came from holds no grant allowing what the request
asks, and nothing changed. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"listed":[...]}`, `{"error":...}` - and
a bare variant the string alone - `"forbidden"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_LISTED: TypeAdapter[list[Identity]] = TypeAdapter(list[Identity])

LISTED = 0
"""Tag for `listed`."""
FORBIDDEN = 1
"""Tag for `forbidden`."""
ERROR = 2
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Listed):
        return tagged(LISTED, json(frame.listed, _LISTED))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == LISTED:
        return Listed(listed=parse(_LISTED, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
