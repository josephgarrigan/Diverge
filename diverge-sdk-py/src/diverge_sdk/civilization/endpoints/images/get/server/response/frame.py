"""What a server's response frame carries for a get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.images.list.server.response.image import Image
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Found", "ErrorVariant", "encode", "decode"]


class Found(Strict):
    """The image, as the list reports it. Tag `0`."""

    found: Image


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Found | Literal["not_found"] | Literal["forbidden"] | ErrorVariant
"""A get's answer: the image, that there is none, forbidden, or a
failure.

A get is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one
byte saying which — `0` for `Found`, `1` for `NotFound`, `2` for
`Forbidden`, `3` for `Error` — and the rest is that variant's own
JSON: one `Image` for the first, as a list reports it; nothing for the
second and the third; the error for the fourth.

# One answer, one failure

`NotFound` is an ANSWER: the civilization looked, and it keeps no record of
the provider, or the listing of its Store there holds no image of the
digest, and nothing is retried. An `Error` is the absence of an
answer: the civilization could not look — the provider is not connected now,
has no Store, or its listing failed.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Where the answer is a stream it comes as an error
does: exactly one, with nothing before it, then the finish. Nothing is
retried. See `grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

FOUND = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(Image, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
