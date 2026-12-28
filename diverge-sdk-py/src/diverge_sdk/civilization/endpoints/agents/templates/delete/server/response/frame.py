"""What a server's response frame carries for an agent templates delete."""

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
    "DELETED",
    "NOT_FOUND",
    "IN_USE",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

DELETED = 0
NOT_FOUND = 1
IN_USE = 2
FORBIDDEN = 3
ERROR = 4


class ErrorVariant(Strict):
    """A failure. See `shared.error.Error` for why it says so little. Tag
    `4`."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "in_use", "forbidden"] | ErrorVariant
"""A delete's answer: the template is deleted, no template has the id,
an agent was made from it, forbidden, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which (`0` deleted, `1` not_found, `2` in_use, `3` forbidden,
`4` error) and only the error carries anything after it.

`not_found` and `in_use` are ANSWERS: the civilization looked, and either
no template of the caller's has the id, or one does and an agent of
the caller's was made from it, and in either case nothing was
deleted and nothing is retried: the caller has the wrong id, or
deletes the agents and asks again. An `error` is the absence of an
answer: the template is as it was.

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
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "in_use": IN_USE, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
