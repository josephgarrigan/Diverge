"""What a server's response frame carries for a delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure, in the civilization's words or the provider's. Tag `6`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["deleted"] | Literal["in_use"] | Literal["platform_not_held"] | Literal["not_found"] | Literal["unsupported"] | Literal["forbidden"] | ErrorVariant
"""A delete's answer: deleted, or why nothing was.

A delete is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads with
one byte saying which — `0` for `Deleted`, `1` for `InUse`, `2` for
`PlatformNotHeld`, `3` for `NotFound`, `4` for `Unsupported`, `5` for
`Forbidden`, `6` for `Error` — and the rest is the error's JSON for
the last, and nothing for the others.

# All, or nothing

After `Deleted` the image is gone, or the platforms named of it are.
After every other answer nothing was deleted: the image and every
platform the civilization held of it are as they were.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Nothing is retried. See `grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case — `"deleted"`, `"in_use"`, `{"error":…}`. The wire is the tag
byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELETED = 0
IN_USE = 1
PLATFORM_NOT_HELD = 2
NOT_FOUND = 3
UNSUPPORTED = 4
FORBIDDEN = 5
ERROR = 6


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "deleted":
        return tagged(DELETED)
    if frame == "in_use":
        return tagged(IN_USE)
    if frame == "platform_not_held":
        return tagged(PLATFORM_NOT_HELD)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "unsupported":
        return tagged(UNSUPPORTED)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == IN_USE:
        return "in_use"
    if tag == PLATFORM_NOT_HELD:
        return "platform_not_held"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
