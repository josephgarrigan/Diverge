"""What a server's response frame carries for a agent templates tag."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "ErrorVariant",
    "TAGGED",
    "NOT_FOUND",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

TAGGED = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


class ErrorVariant(Strict):
    """A failure: the tags are as they were. See `shared.error.Error` for
    why it says so little. Tag `3`."""

    error: shared_error.Error


Frame = Literal["tagged", "not_found", "forbidden"] | ErrorVariant
"""A tag's answer: the tags are on, none is the one named, forbidden,
or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one
byte saying which (`0` tagged, `1` not_found, `2` forbidden, `3`
error) and only the error carries anything after it.

`not_found` is an ANSWER: the civilization looked, and none of the
caller's is the one named, and nothing is retried: the caller has
the wrong id. An `error` is the absence of an answer: the
civilization could not change the tags, for whatever reason it knows, and
the tags are as they were.

`forbidden` is an answer every endpoint has: the account the request is
served for, or the tool the request came from, holds no grant allowing
what the request asks over what it names, and nothing changed (see
`civilization.grant`). As JSON, for a client that prints what the civilization
answered: the variant, snake case, over its payload, and a bare variant
the string alone; the wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"tagged": TAGGED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == TAGGED:
        return "tagged"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
