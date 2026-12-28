"""What a server's response frame carries for a providers delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure; nothing changed. Tag `5`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["deleted"] | Literal["not_found"] | Literal["enabled"] | Literal["in_use"] | Literal["forbidden"] | ErrorVariant
"""A providers delete's answer: deleted, no record of the identity, still
enabled, in use, forbidden, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which, in the order of the variants, and the error carries its
JSON after it.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks, and nothing changed.
See `grant`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELETED = 0
NOT_FOUND = 1
ENABLED = 2
IN_USE = 3
FORBIDDEN = 4
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "deleted":
        return tagged(DELETED)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "enabled":
        return tagged(ENABLED)
    if frame == "in_use":
        return tagged(IN_USE)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ENABLED:
        return "enabled"
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
