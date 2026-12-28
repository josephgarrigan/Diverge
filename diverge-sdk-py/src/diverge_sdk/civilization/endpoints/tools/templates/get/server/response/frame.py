"""What a server's response frame carries for a get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.tools.templates.list.server.response.listed import Listed
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Found", "ErrorVariant", "encode", "decode"]


class Found(Strict):
    """The template, as the list reports it. Tag `0`."""

    found: Listed


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Found | Literal["not_found", "forbidden"] | ErrorVariant
"""A get's answer: the template, no template is the one named, or a
failure.

A get is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which — `0` for `found`, `1` for `not_found`, `2` for
`forbidden`, `3` for `error` — and the rest is that variant's own JSON:
one `Listed` for the first, as a list reports it; nothing for the
second; the error for the third.

# One answer, one failure

`not_found` is an ANSWER: the civilization looked, and no template of the
caller's is the one named, and nothing is retried. An `error` is the
absence of an answer: the civilization could not look, for whatever reason it
knows.

# Forbidden

`forbidden` is an answer every endpoint has: the account the request is
served for — the connection's — or the tool the request came from holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`grant`.

A request that says `"arguments": true` asks one thing more: the
`arguments` action over the template, beside the `get`. A caller without
it is answered `Forbidden`, and no part of the template is sent; the
same request saying `false` is judged by the `get` alone.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this.

The bare answers:

- `"not_found"`: No template of the caller's is the one named. Tag `1`.
- `"forbidden"`: The account the request is served for holds no grant
  allowing it; nothing changed. Tag `2`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

FOUND = 0
"""Tag for `found`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""

_BARE = {"not_found": NOT_FOUND, "forbidden": FORBIDDEN}
"""The tag of each bare answer."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(Listed, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
