"""What a server's response frame carries for a templates create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Created", "Exists", "ErrorVariant", "encode", "decode"]


class Created(Strict):
    """The template is made, and this is its id. Tag `0`."""

    created: str


class Exists(Strict):
    """A template of the same hash was made before, and this is its id;
    nothing was made. Tag `1`."""

    exists: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    Nothing is held. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Created | Exists | Literal["forbidden"] | ErrorVariant
"""A create's answer: the template is made, under this id; a template of
the same hash was made before, and this is its id; or a failure.

A create is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which — `0` for `created`, `1` for `exists`, `2` for `forbidden`,
`3` for `error` — and the rest is that variant's own JSON: the id as a
JSON string for the first two, the error for the third.

# Exists is not a failure

`exists` is an ANSWER: the civilization holds a template of exactly this hash
already, made by a create or declared by an agent's program, and it made
nothing — the id answered is the one that template has, and nothing is
retried. An `error` is the absence of an
answer: the template could not be made, for whatever reason the civilization
knows, and nothing is held.

# Forbidden

`forbidden` is an answer every endpoint has: the account the request is
served for — the connection's — or the tool the request came from holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this.

The bare answers:

- `"forbidden"`: The account the request is served for holds no grant
  allowing it; nothing changed. Tag `2`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
"""Tag for `created`."""
EXISTS = 1
"""Tag for `exists`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Created):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, Exists):
        return tagged(EXISTS, json(frame.exists))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return Created(created=parse(str, rest))
    if tag == EXISTS:
        return Exists(exists=parse(str, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
