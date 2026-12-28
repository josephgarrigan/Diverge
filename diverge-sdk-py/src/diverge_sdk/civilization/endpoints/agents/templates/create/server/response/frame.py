"""What a server's response frame carries for an agent templates create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Created",
    "Exists",
    "ErrorVariant",
    "CREATED",
    "EXISTS",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

CREATED = 0
EXISTS = 1
FORBIDDEN = 2
ERROR = 3


class Created(Strict):
    """The template is made, and this is its id. Tag `0`."""

    created: str


class Exists(Strict):
    """A template of the same hash was made before, and this is its id;
    nothing was made. Tag `1`."""

    exists: str


class ErrorVariant(Strict):
    """A failure. See `shared.error.Error` for why it says so little. Tag
    `3`."""

    error: shared_error.Error


Frame = Created | Exists | Literal["forbidden"] | ErrorVariant
"""A create's answer: the template is made, under this id; a template
of the same hash was made before, and this is its id; forbidden; or
a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which (`0` created, `1` exists, `2` forbidden, `3` error) and
the rest is that variant's own JSON: the id as a JSON string for the
first two, the error for the last.

`exists` is an ANSWER, not a failure: the caller holds a template of
exactly this hash already, and the civilization made nothing; the id
answered is the one the caller has. An `error` is the absence of an
answer: the template could not be made, and nothing is held.

`forbidden` is an answer every endpoint has: the account the request is
served for, or the tool the request came from, holds no grant allowing
what the request asks over what it names, and nothing changed (see
`civilization.grant`). As JSON, for a client that prints what the civilization
answered: the variant, snake case, over its payload, and a bare variant
the string alone; the wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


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
