"""What a server's response frame carries for requests respond."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "RESPONDED", "NOT_FOUND", "NOT_RESPONDABLE", "FORBIDDEN", "ERROR", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `4`.

    Nothing changed. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Literal["responded", "not_found", "not_respondable", "forbidden"] | ErrorVariant
"""A respond's answer: the answer was taken, no pending request made of
the caller has the id, the request takes no answer, forbidden, or a
failure.

A respond is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads with
one byte saying which - `0` for `Responded`, `1` for `NotFound`, `2` for
`NotRespondable`, `3` for `Forbidden`, `4` for `Error` - and only the
error carries anything after it.

# Answers, and one failure

`NotFound` and `NotRespondable` are ANSWERS: the civilization looked, and
either no request pending made of the caller has the id - none ever had
it, it was answered already, its creator took it back, or it is made of
others - or one does and takes no answer. In either case nothing
changed. An `Error` is the absence of an answer: the civilization could not
take it, for whatever reason it knows.

# Forbidden

Answering takes no grant: `Forbidden` is the answer to an account that
is one no more, and nothing changed.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload - `{"error":...}` - and a bare variant the string
alone - `"responded"`, `"not_found"`. The wire is the tag byte and the
payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

RESPONDED = 0
"""Tag for `responded`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
NOT_RESPONDABLE = 2
"""Tag for `not_respondable`."""
FORBIDDEN = 3
"""Tag for `forbidden`."""
ERROR = 4
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"responded": RESPONDED, "not_found": NOT_FOUND, "not_respondable": NOT_RESPONDABLE, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == RESPONDED:
        return "responded"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == NOT_RESPONDABLE:
        return "not_respondable"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
