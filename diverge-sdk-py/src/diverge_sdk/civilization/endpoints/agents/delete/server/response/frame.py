"""What a server's response frame carries for an agents delete."""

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
    "ACTIVE",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

DELETED = 0
NOT_FOUND = 1
ACTIVE = 2
FORBIDDEN = 3
ERROR = 4


class ErrorVariant(Strict):
    """A failure. See `shared.error.Error` for why it says so little. Tag
    `4`."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "active", "forbidden"] | ErrorVariant
"""A delete's answer: the agent is deleted, no agent is the one named,
the agent is active, forbidden, or a failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which (`0` deleted, `1` not_found, `2` active, `3` forbidden,
`4` error) and only the error carries anything after it.

`not_found` and `active` are ANSWERS: the civilization looked, and either
no agent of the caller's is the one named, or one is and it is
active (a loop running in it, an exchange in flight for it, or a tool
that would go with it, one it owns or one nothing else has, asked a call
or a read still unanswered), and
in either case nothing was deleted and nothing is retried: the caller
has the wrong name, or waits for the loop to end and asks again. An
`error` is the absence of an answer: the civilization could not delete the
agent, for whatever reason it knows, and the agent is as it was.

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
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "active": ACTIVE, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ACTIVE:
        return "active"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
